use crate::{compact_array::CompactArray, protocol::Decode};

#[derive(Clone)]
struct FetchRequestTopicId {
    pub topic_id: u128,
}

impl Decode for FetchRequestTopicId {
    fn decode<B: bytes::Buf>(buf: &mut B) -> anyhow::Result<Self> {
        let topic_id = u128::decode(buf)?;
        Ok(Self { topic_id })
    }
}

pub struct FetchRequest {
    pub topics: Vec<u128>,
}

impl Decode for FetchRequest {
    fn decode<B: bytes::Buf>(buf: &mut B) -> anyhow::Result<Self> {
        u32::decode(buf)?;
        u32::decode(buf)?;
        u32::decode(buf)?;
        u8::decode(buf)?;
        u32::decode(buf)?;
        u32::decode(buf)?;
        let topics = CompactArray::<FetchRequestTopicId>::decode(buf)?;
        Ok(Self {
            topics: topics.data.iter().map(|x| x.topic_id).collect(),
        })
    }
}
