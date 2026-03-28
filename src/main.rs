use std::{io::ErrorKind, sync::Arc};

use anyhow::Result;
use bytes::BytesMut;
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::{TcpListener, TcpStream},
};

use crate::{
    api_versions_response::ApiVersionsResponse,
    compact_array::CompactArray,
    describe_topic_partitions_response::DescribeTopicPartitionsResponse,
    fetch_response::FetchResponse,
    log_files::{read_messages, read_metadata, write_messages},
    produce_request::ProduceTopicRequest,
    produce_response::ProduceResponse,
    protocol::{Decode, Encode},
    request::{Request, RequestBody},
    response::{Response, ResponseBody, ResponseHeader},
    topic::Topic,
};

pub mod api_versions_request;
pub mod api_versions_response;
pub mod compact_array;
pub mod compact_record;
pub mod compact_string;
pub mod describe_topic_partitions_request;
pub mod describe_topic_partitions_response;
pub mod fetch_request;
pub mod fetch_response;
pub mod kafka_string;
pub mod log_files;
pub mod partition;
pub mod produce_request;
pub mod produce_response;
pub mod protocol;
pub mod record_batch;
pub mod request;
pub mod response;
pub mod topic;
pub mod varint;

async fn handle_request(stream: &mut TcpStream, topics: Arc<Vec<Topic>>) -> Result<bool> {
    let mut size_buf = [0u8; 4];
    match stream.read_exact(&mut size_buf).await {
        Ok(_) => (),
        Err(err) if err.kind() == ErrorKind::UnexpectedEof => {
            return Ok(true);
        }
        Err(err) => {
            return Err(err.into());
        }
    }
    let message_size = u32::from_be_bytes(size_buf) as usize;
    let mut buf = vec![0u8; message_size];
    stream.read_exact(&mut buf).await?;
    let mut slice = &buf[..];
    let request = Request::decode(&mut slice)?;

    let mut response_header = ResponseHeader {
        correlation_id: request.header.correlation_id,
        tag_buffer: 0,
    };

    let response_body = match request.body {
        RequestBody::ApiVersions(_) => {
            response_header.tag_buffer = 1; // Hack for header v0
            let body = if request.header.request_api_version > 4 {
                ApiVersionsResponse::from_error(35)
            } else {
                ApiVersionsResponse::from_error(0)
            };
            ResponseBody::ApiVersions(body)
        }
        RequestBody::DescribeTopicPartitions(body) => {
            let mut requested_topics = body
                .topics
                .data
                .into_iter()
                .map(|name| {
                    topics
                        .iter()
                        .find(|t| t.topic_name.data == name.data)
                        .cloned()
                        .unwrap_or_else(|| Topic::from_name(name))
                })
                .collect::<Vec<_>>();
            requested_topics.sort_unstable_by_key(|x| x.topic_name.data.clone());
            let body = DescribeTopicPartitionsResponse::from(CompactArray {
                data: requested_topics,
            });
            ResponseBody::DescribeTopicPartitions(body)
        }
        RequestBody::Fetch(body) => {
            let data = body
                .topics
                .into_iter()
                .map(|t| {
                    (
                        t.topic_id,
                        if let Some(topic) = topics
                            .iter()
                            .find(|x| t.topic_id == x.topic_id)
                            .map(|topic| topic)
                        {
                            let mut batch = vec![];
                            for partition_id in t.partition_id {
                                batch.extend_from_slice(
                                    &read_messages(&topic.topic_name.data, partition_id)
                                        .unwrap_or_default(),
                                );
                            }
                            Some(batch)
                        } else {
                            None
                        },
                    )
                })
                .collect::<Vec<_>>();
            let body = FetchResponse::from(&data);
            ResponseBody::Fetch(body)
        }
        RequestBody::Produce(body) => ResponseBody::Produce(ProduceResponse::from(
            &body
                .topics
                .data
                .iter()
                .map(|topic| (topic.clone(), produce_topic(&topic, Arc::clone(&topics))))
                .collect::<Vec<_>>(),
        )),
    };

    let response = Response {
        header: response_header,
        body: response_body,
    };

    let mut buf = BytesMut::new();
    response.encode(&mut buf);

    let payload_len = (buf.len() - 4) as u32;
    buf[..4].copy_from_slice(&payload_len.to_be_bytes());

    stream.write_all(&buf).await?;

    Ok(false)
}

fn produce_topic(topic: &ProduceTopicRequest, topics: Arc<Vec<Topic>>) -> bool {
    if let Some(stored_topic) = topics.iter().find(|t| t.topic_name.data == topic.name.data) {
        if topic.partitions.data.len() != 1 {
            return false;
        }
        for partition in &topic.partitions.data {
            if stored_topic
                .partitions
                .data
                .iter()
                .find(|p| p.partition_index == partition.partition_index)
                .is_none()
            {
                return false;
            }
        }
        let partition = &topic.partitions.data[0];
        if let Err(error) = write_messages(
            &topic.name.data,
            partition.partition_index,
            &partition.record_batch,
        ) {
            println!("{:?}", error);
        }
        true
    } else {
        false
    }
}

async fn handle_connection(mut stream: TcpStream, topics: Arc<Vec<Topic>>) -> Result<()> {
    let mut close_connection = false;
    while !close_connection {
        let topics = Arc::clone(&topics);
        close_connection = handle_request(&mut stream, topics).await?;
    }
    Ok(())
}

#[tokio::main]
async fn main() -> Result<()> {
    let listener = TcpListener::bind("127.0.0.1:9092").await?;

    let metadata =
        read_metadata("/tmp/kraft-combined-logs/__cluster_metadata-0/00000000000000000000.log")
            .ok()
            .unwrap_or_default();

    let topics = Arc::new(metadata);

    loop {
        let (stream, _) = listener.accept().await?;
        let topics = Arc::clone(&topics);
        tokio::spawn(async move {
            handle_connection(stream, topics)
                .await
                .expect("Connection handling should have no errors");
        });
    }
}
