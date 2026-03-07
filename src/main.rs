use std::{fs, io::ErrorKind};

use anyhow::Result;
use bytes::{Buf, Bytes, BytesMut};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::{TcpListener, TcpStream},
};

use crate::{
    api_versions_response::ApiVersionsResponse,
    compact_array::CompactArray,
    compact_string::CompactString,
    describe_topic_partitions_response::DescribeTopicPartitionsResponse,
    partition::Partition,
    protocol::{Decode, Encode},
    request::Request,
    response::{Response, ResponseBody, ResponseHeader},
    topic::Topic,
    varint::Varint,
};

pub mod api_versions_request;
pub mod api_versions_response;
pub mod compact_array;
pub mod compact_string;
pub mod describe_topic_partitions_request;
pub mod describe_topic_partitions_response;
pub mod kafka_string;
pub mod metadata_record_value;
pub mod partition;
pub mod protocol;
pub mod request;
pub mod response;
pub mod topic;
pub mod varint;

async fn handle_request(stream: &mut TcpStream) -> Result<bool> {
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
        request::RequestBody::ApiVersions(_) => {
            response_header.tag_buffer = 1; // Hack for header v0
            let body = if request.header.request_api_version > 4 {
                ApiVersionsResponse::from_error(35)
            } else {
                ApiVersionsResponse::from_error(0)
            };
            ResponseBody::ApiVersions(body)
        }
        request::RequestBody::DescribeTopicPartitions(body) => {
            let topics = body
                .topics
                .data
                .into_iter()
                .map(|name| Topic::from_name(name))
                .collect::<Vec<_>>();
            let body = DescribeTopicPartitionsResponse::from(CompactArray { data: topics });
            ResponseBody::DescribeTopicPartitions(body)
        }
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

async fn handle_connection(mut stream: TcpStream) -> Result<()> {
    let mut close_connection = false;
    while !close_connection {
        close_connection = handle_request(&mut stream).await?;
    }
    Ok(())
}

fn read_metadata(path: &str) -> Result<Vec<Topic>> {
    let data = fs::read(path)?;
    let mut buf = Bytes::from(data);
    _ = buf.get_u64();
    let first_batch_length = buf.get_u32() as usize;
    buf.advance(first_batch_length - 12);

    let mut topics = Vec::new();
    while buf.remaining() > 0 {
        buf.advance(8 + 4 + 4 + 1 + 4 + 2 + 4 + 8 + 8 + 8 + 2 + 4);
        Varint::decode(&mut buf)?;
        u8::decode(&mut buf)?;
        Varint::decode(&mut buf)?;
        Varint::decode(&mut buf)?;
        CompactString::decode(&mut buf)?;
        let values_length = Varint::decode(&mut buf)?;
        let mut topic = Topic::decode(&mut buf)?;
        Varint::decode(&mut buf)?;
        for _ in 1..values_length.value as usize {
            let partition = Partition::decode(&mut buf)?;
            topic.add_partition(partition);
        }
        topics.push(topic);
    }
    Ok(topics)
}

#[tokio::main]
async fn main() -> Result<()> {
    let listener = TcpListener::bind("127.0.0.1:9092").await?;

    // let metadata =
    // read_metadata("/tmp/kraft-combined-logs/__cluster_metadata-0/00000000000000000000.log");

    loop {
        let (stream, _) = listener.accept().await?;
        tokio::spawn(async move {
            handle_connection(stream)
                .await
                .expect("Connection handling should have no errors");
        });
    }
}
