use crate::{compact_array::CompactArray, protocol::Decode};

#[derive(Clone)]
pub struct FetchRequestTopic {
    pub topic_id: u128,
    pub partition_id: Vec<u32>,
}

#[derive(Clone)]
struct FetchRequestPartition {
    partition_id: u32,
    current_leader_epoch: u32,
    fetch_offset: u64,
    last_fetched_epoch: u32,
    log_start_offset: u64,
    partition_max_bytes: u32,
}

impl Decode for FetchRequestPartition {
    fn decode<B: bytes::Buf>(buf: &mut B) -> anyhow::Result<Self> {
        let partition_id = u32::decode(buf)?;
        let current_leader_epoch = u32::decode(buf)?;
        let fetch_offset = u64::decode(buf)?;
        let last_fetched_epoch = u32::decode(buf)?;
        let log_start_offset = u64::decode(buf)?;
        let partition_max_bytes = u32::decode(buf)?;
        Ok(Self {
            partition_id,
            current_leader_epoch,
            fetch_offset,
            last_fetched_epoch,
            log_start_offset,
            partition_max_bytes,
        })
    }
}

impl Decode for FetchRequestTopic {
    fn decode<B: bytes::Buf>(buf: &mut B) -> anyhow::Result<Self> {
        let topic_id = u128::decode(buf)?;
        let partitions = CompactArray::<FetchRequestPartition>::decode(buf)?;
        Ok(Self {
            topic_id,
            partition_id: partitions.data.iter().map(|p| p.partition_id).collect(),
        })
    }
}

pub struct FetchRequest {
    pub topics: Vec<FetchRequestTopic>,
}

impl Decode for FetchRequest {
    fn decode<B: bytes::Buf>(buf: &mut B) -> anyhow::Result<Self> {
        u32::decode(buf)?;
        u32::decode(buf)?;
        u32::decode(buf)?;
        u8::decode(buf)?;
        u32::decode(buf)?;
        u32::decode(buf)?;
        let topics = CompactArray::<FetchRequestTopic>::decode(buf)?;
        Ok(Self {
            topics: topics.data,
        })
    }
}
