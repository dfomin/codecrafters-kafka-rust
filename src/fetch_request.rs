use crate::{compact_array::CompactArray, protocol::Decode};

#[derive(Clone)]
struct FetchRequestPartition {
    partition_id: u32,
    _current_leader_epoch: u32,
    _fetch_offset: u64,
    _last_fetched_epoch: u32,
    _log_start_offset: u64,
    _partition_max_bytes: u32,
}

impl Decode for FetchRequestPartition {
    fn decode<B: bytes::Buf>(buf: &mut B) -> anyhow::Result<Self> {
        let partition_id = u32::decode(buf)?;
        let _current_leader_epoch = u32::decode(buf)?;
        let _fetch_offset = u64::decode(buf)?;
        let _last_fetched_epoch = u32::decode(buf)?;
        let _log_start_offset = u64::decode(buf)?;
        let _partition_max_bytes = u32::decode(buf)?;
        Ok(Self {
            partition_id,
            _current_leader_epoch,
            _fetch_offset,
            _last_fetched_epoch,
            _log_start_offset,
            _partition_max_bytes,
        })
    }
}

#[derive(Clone)]
pub struct FetchRequestTopic {
    pub topic_id: u128,
    pub partition_id: Vec<u32>,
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
