use crate::{compact_array::CompactArray, protocol::Encode, topic::Topic};

pub struct DescribeTopicPartitionsResponse {
    throttle_time_ms: u32,
    topics: CompactArray<Topic>,
    next_cursor: i8,
    tag_buffer: u8,
}

impl DescribeTopicPartitionsResponse {
    pub fn from(topics: CompactArray<Topic>) -> Self {
        Self {
            throttle_time_ms: 0,
            topics,
            next_cursor: -1,
            tag_buffer: 0,
        }
    }
}

impl Encode for DescribeTopicPartitionsResponse {
    fn encode<B: bytes::BufMut>(&self, buf: &mut B) {
        self.throttle_time_ms.encode(buf);
        self.topics.encode(buf);
        self.next_cursor.encode(buf);
        self.tag_buffer.encode(buf);
    }
}
