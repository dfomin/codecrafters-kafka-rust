use crate::{compact_array::CompactArray, protocol::Encode};

#[derive(Clone)]
struct ApiKeys {
    api_key: u16,
    min_version: u16,
    max_version: u16,
    tag_buffer: u8,
}

impl Encode for ApiKeys {
    fn encode<B: bytes::BufMut>(&self, buf: &mut B) {
        self.api_key.encode(buf);
        self.min_version.encode(buf);
        self.max_version.encode(buf);
        self.tag_buffer.encode(buf);
    }
}

pub struct ApiVersionsResponse {
    error_code: u16,
    api_keys: CompactArray<ApiKeys>,
    throttle_time_ms: u32,
    tag_buffer: u8,
}

impl ApiVersionsResponse {
    pub fn from_error(error_code: u16) -> Self {
        let api_key = ApiKeys {
            api_key: 18,
            min_version: 0,
            max_version: 4,
            tag_buffer: 0,
        };

        let describe_topic_partitions = ApiKeys {
            api_key: 75,
            min_version: 0,
            max_version: 0,
            tag_buffer: 0,
        };

        let fetch = ApiKeys {
            api_key: 1,
            min_version: 0,
            max_version: 16,
            tag_buffer: 0,
        };

        let produce = ApiKeys {
            api_key: 0,
            min_version: 0,
            max_version: 11,
            tag_buffer: 0,
        };

        Self {
            error_code,
            api_keys: CompactArray {
                data: vec![api_key, describe_topic_partitions, fetch, produce],
            },
            throttle_time_ms: 0,
            tag_buffer: 0,
        }
    }
}

impl Encode for ApiVersionsResponse {
    fn encode<B: bytes::BufMut>(&self, buf: &mut B) {
        self.error_code.encode(buf);
        self.api_keys.encode(buf);
        self.throttle_time_ms.encode(buf);
        self.tag_buffer.encode(buf);
    }
}
