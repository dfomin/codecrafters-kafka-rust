use crate::{compact_array::CompactArray, protocol::Encode, topic::Topic};

pub struct FetchResponse {
    throttle_time_ms: u32,
    error_code: u16,
    session_id: u32,
    topics: CompactArray<Topic>,
    tag_buffer: u8,
}

impl FetchResponse {
    pub fn from() -> Self {
        Self {
            throttle_time_ms: 0,
            error_code: 0,
            session_id: 0,
            topics: CompactArray { data: Vec::new() },
            tag_buffer: 0,
        }
    }
}

impl Encode for FetchResponse {
    fn encode<B: bytes::BufMut>(&self, buf: &mut B) {
        self.throttle_time_ms.encode(buf);
        self.error_code.encode(buf);
        self.session_id.encode(buf);
        self.topics.encode(buf);
        self.tag_buffer.encode(buf);
    }
}
