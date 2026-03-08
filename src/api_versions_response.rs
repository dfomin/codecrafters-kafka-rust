use crate::protocol::Encode;

struct ApiKeys {
    api_key: u16,
    min_version: u16,
    max_version: u16,
    tag_buffer: u8,
}

pub struct ApiVersionsResponse {
    error_code: u16,
    api_keys: Vec<ApiKeys>,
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

        Self {
            error_code,
            api_keys: vec![api_key, describe_topic_partitions, fetch],
            throttle_time_ms: 0,
            tag_buffer: 0,
        }
    }
}

impl Encode for ApiVersionsResponse {
    fn encode<B: bytes::BufMut>(&self, buf: &mut B) {
        buf.put_u16(self.error_code);
        buf.put_u8(self.api_keys.len() as u8 + 1);
        for api_key in &self.api_keys {
            buf.put_u16(api_key.api_key);
            buf.put_u16(api_key.min_version);
            buf.put_u16(api_key.max_version);
            buf.put_u8(api_key.tag_buffer);
        }
        buf.put_u32(self.throttle_time_ms);
        buf.put_u8(self.tag_buffer);
    }
}
