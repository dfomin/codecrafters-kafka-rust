use crate::{compact_array::CompactArray, compact_string::CompactString, protocol::Decode};

#[derive(Clone)]
struct RequestPayload {
    topic_name: CompactString,
    tag_buffer: u8,
}

impl Decode for RequestPayload {
    fn decode<B: bytes::Buf>(buf: &mut B) -> anyhow::Result<Self> {
        let topic_name = CompactString::decode(buf)?;
        let tag_buffer = u8::decode(buf)?;
        Ok(Self {
            topic_name,
            tag_buffer,
        })
    }
}

pub struct DescribeTopicPartitionsRequest {
    pub topics: CompactArray<CompactString>,
    pub response_partition_limit: u32,
    pub cursor: i8,
    pub tag_buffer: u8,
}

impl Decode for DescribeTopicPartitionsRequest {
    fn decode<B: bytes::Buf>(buf: &mut B) -> anyhow::Result<Self> {
        let topics = CompactArray::<RequestPayload>::decode(buf)?;
        Ok(Self {
            topics: CompactArray {
                data: topics
                    .data
                    .into_iter()
                    .map(|payload| payload.topic_name)
                    .collect(),
            },
            response_partition_limit: 0,
            cursor: 0,
            tag_buffer: 0,
        })
    }
}
