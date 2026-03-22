use crate::{
    api_versions_response::ApiVersionsResponse,
    describe_topic_partitions_response::DescribeTopicPartitionsResponse,
    fetch_response::FetchResponse, produce_response::ProduceResponse, protocol::Encode,
};

pub struct ResponseHeader {
    pub correlation_id: u32,
    pub tag_buffer: u8,
}

pub enum ResponseBody {
    ApiVersions(ApiVersionsResponse),
    DescribeTopicPartitions(DescribeTopicPartitionsResponse),
    Fetch(FetchResponse),
    Produce(ProduceResponse),
}

pub struct Response {
    pub header: ResponseHeader,
    pub body: ResponseBody,
}

impl Encode for Response {
    fn encode<B: bytes::BufMut>(&self, buf: &mut B) {
        0u32.encode(buf);
        self.header.correlation_id.encode(buf);
        if self.header.tag_buffer == 0 {
            self.header.tag_buffer.encode(buf);
        }
        match &self.body {
            ResponseBody::ApiVersions(body) => {
                body.encode(buf);
            }
            ResponseBody::DescribeTopicPartitions(body) => {
                body.encode(buf);
            }
            ResponseBody::Fetch(body) => {
                body.encode(buf);
            }
            ResponseBody::Produce(body) => {
                body.encode(buf);
            }
        }
    }
}
