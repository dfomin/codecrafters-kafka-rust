use anyhow::Result;

use crate::{
    api_versions_request::ApiVersionsRequest,
    describe_topic_partitions_request::DescribeTopicPartitionsRequest, fetch_request::FetchRequest,
    kafka_string::KafkaString, produce_request::ProduceRequest, protocol::Decode,
};

pub struct RequestHeader {
    pub request_api_key: u16,
    pub request_api_version: u16,
    pub correlation_id: u32,
    pub client_id: KafkaString,
    pub tag_buffer: u8,
}

pub enum RequestBody {
    ApiVersions(ApiVersionsRequest),
    DescribeTopicPartitions(DescribeTopicPartitionsRequest),
    Fetch(FetchRequest),
    Produce(ProduceRequest),
}

pub struct Request {
    pub header: RequestHeader,
    pub body: RequestBody,
}

impl Decode for Request {
    fn decode<B: bytes::Buf>(buf: &mut B) -> Result<Self> {
        let request_api_key = u16::decode(buf)?;
        let request_api_version = u16::decode(buf)?;
        let correlation_id = u32::decode(buf)?;
        let client_id = KafkaString::decode(buf)?;
        let tag_buffer = u8::decode(buf)?;
        let request_header = RequestHeader {
            request_api_key,
            request_api_version,
            correlation_id,
            client_id,
            tag_buffer,
        };

        let request_body = match request_api_key {
            18 => RequestBody::ApiVersions(ApiVersionsRequest::decode(buf)?),
            75 => {
                RequestBody::DescribeTopicPartitions(DescribeTopicPartitionsRequest::decode(buf)?)
            }
            1 => RequestBody::Fetch(FetchRequest::decode(buf)?),
            0 => RequestBody::Produce(ProduceRequest::decode(buf)?),
            _ => panic!("Unsupported API"),
        };

        Ok(Self {
            header: request_header,
            body: request_body,
        })
    }
}
