use crate::{
    compact_array::CompactArray, compact_string::CompactString, protocol::Decode, topic::Topic,
};

pub struct DescribeTopicPartitionsRequest {
    pub topics: CompactArray<CompactString>,
    pub response_partition_limit: u32,
    pub cursor: i8,
    pub tag_buffer: u8,
}

impl Decode for DescribeTopicPartitionsRequest {
    fn decode<B: bytes::Buf>(buf: &mut B) -> anyhow::Result<Self> {
        let topics = CompactArray::decode(buf)?;
        Ok(Self {
            topics,
            response_partition_limit: 0,
            cursor: 0,
            tag_buffer: 0,
        })
    }
}
