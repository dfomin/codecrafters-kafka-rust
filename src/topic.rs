use crate::{
    compact_array::CompactArray,
    compact_string::CompactString,
    partition::Partition,
    protocol::{Decode, Encode},
    varint::Varint,
};

#[derive(Clone)]
pub struct Topic {
    pub error_code: u16,
    pub topic_name: CompactString,
    pub topic_id: u128,
    pub is_internal: u8,
    pub partitions: CompactArray<Partition>,
    pub topic_authorized_operations: u32,
    pub tag_buffer: u8,
}

impl Topic {
    pub fn from_name(topic_name: CompactString) -> Self {
        Self {
            error_code: 3,
            topic_name,
            topic_id: 0,
            is_internal: 0,
            partitions: CompactArray { data: Vec::new() },
            topic_authorized_operations: 0,
            tag_buffer: 0,
        }
    }
}

impl Encode for Topic {
    fn encode<B: bytes::BufMut>(&self, buf: &mut B) {
        self.error_code.encode(buf);
        self.topic_name.encode(buf);
        self.topic_id.encode(buf);
        self.is_internal.encode(buf);
        self.partitions.encode(buf);
        self.topic_authorized_operations.encode(buf);
        self.tag_buffer.encode(buf);
    }
}

impl Decode for Topic {
    fn decode<B: bytes::Buf>(buf: &mut B) -> anyhow::Result<Self> {
        u8::decode(buf)?;
        u8::decode(buf)?;
        u8::decode(buf)?;
        let name = CompactString::decode(buf)?;
        let topic_id = u128::decode(buf)?;
        Varint::decode(buf)?;
        let mut topic = Self::from_name(name);
        topic.error_code = 0;
        topic.topic_id = topic_id;
        Ok(topic)
    }
}
