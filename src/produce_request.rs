use crate::{
    compact_array::CompactArray, compact_string::CompactString, protocol::Decode,
    record_batch::RecordBatch, varint::Varint,
};

#[derive(Clone)]
pub struct ProducePartitionRequest {
    pub partition_index: u32,
    pub record_batch: RecordBatch,
    pub tag_buffer: u8,
}

impl Decode for ProducePartitionRequest {
    fn decode<B: bytes::Buf>(buf: &mut B) -> anyhow::Result<Self> {
        let partition_index = u32::decode(buf)?;
        Varint::decode(buf)?;
        let record_batch = RecordBatch::decode(buf)?;
        let tag_buffer = u8::decode(buf)?;
        Ok(Self {
            partition_index,
            record_batch,
            tag_buffer,
        })
    }
}

#[derive(Clone)]
pub struct ProduceTopicRequest {
    pub name: CompactString,
    pub partitions: CompactArray<ProducePartitionRequest>,
    pub tag_buffer: u8,
}

impl Decode for ProduceTopicRequest {
    fn decode<B: bytes::Buf>(buf: &mut B) -> anyhow::Result<Self> {
        let name = CompactString::decode(buf)?;
        let partitions = CompactArray::decode(buf)?;
        let tag_buffer = u8::decode(buf)?;
        Ok(Self {
            name,
            partitions,
            tag_buffer,
        })
    }
}

pub struct ProduceRequest {
    pub topics: CompactArray<ProduceTopicRequest>,
}

impl Decode for ProduceRequest {
    fn decode<B: bytes::Buf>(buf: &mut B) -> anyhow::Result<Self> {
        CompactString::decode(buf)?;
        u16::decode(buf)?;
        u32::decode(buf)?;
        let topics = CompactArray::<ProduceTopicRequest>::decode(buf)?;
        u8::decode(buf)?;
        Ok(Self { topics })
    }
}
