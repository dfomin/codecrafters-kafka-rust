use crate::{
    compact_array::CompactArray,
    compact_string::CompactString,
    partition::Partition,
    protocol::{Decode, Encode},
    varint::Varint,
};

pub struct Topic {
    error_code: u16,
    topic_name: CompactString,
    topic_id: u128,
    is_internal: u8,
    partitions: CompactArray<Partition>,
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
            partitions: CompactArray { data: Vec::new() },
            topic_authorized_operations: 0,
            tag_buffer: 0,
        }
    }

    pub fn set_topic_id(&mut self, uuid: u128) {
        self.topic_id = uuid;
    }

    pub fn add_partition(&mut self, partition: Partition) {
        self.partitions.data.push(partition);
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
        println!("{}", name.data);
        let topic_id = u128::decode(buf)?;
        Varint::decode(buf)?;
        let mut topic = Self::from_name(name);
        topic.set_topic_id(topic_id);
        Ok(topic)
    }
}
