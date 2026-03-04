use crate::{
    compact_string::CompactString,
    protocol::{Decode, Encode},
};

pub struct Topic {
    error_code: u16,
    topic_name: CompactString,
    topic_id: u32,
    is_internal: u8,
    partitions: Vec<String>,
    topic_authorized_operations: u32,
    tag_buffer: u8,
}

impl Topic {
    pub fn from_name(topic_name: CompactString) -> Self {
        Self {
            error_code: 3,
            topic_name,
            topic_id: 0,
            is_internal: 0,
            partitions: Vec::new(),
            topic_authorized_operations: 0,
            tag_buffer: 0,
        }
    }
}

impl Encode for Topic {
    fn encode<B: bytes::BufMut>(&self, buf: &mut B) {
        self.error_code.encode(buf);
        self.topic_name.encode(buf);
        0u32.encode(buf);
        0u32.encode(buf);
        0u32.encode(buf);
        0u32.encode(buf);
        self.is_internal.encode(buf);
        0u8.encode(buf);
        self.topic_authorized_operations.encode(buf);
        self.tag_buffer.encode(buf);
    }
}

impl Decode for Topic {
    fn decode<B: bytes::Buf>(buf: &mut B) -> anyhow::Result<Self> {
        let topic_name = CompactString::decode(buf)?;
        let _tag_buffer = u8::decode(buf)?;
        Ok(Self::from_name(topic_name))
    }
}
