use std::fs;

use anyhow::Result;
use bytes::{Buf, Bytes};

use crate::{
    compact_string::CompactString, partition::Partition, protocol::Decode, topic::Topic,
    varint::Varint,
};

pub fn read_metadata(path: &str) -> Result<Vec<Topic>> {
    let data = fs::read(path)?;
    let mut buf = Bytes::from(data);
    _ = buf.get_u64();
    let first_batch_length = buf.get_u32() as usize;
    buf.advance(first_batch_length);

    let mut topics = Vec::new();
    while buf.remaining() > 0 {
        buf.advance(8 + 4 + 4 + 1 + 4 + 2 + 4 + 8 + 8 + 8 + 2 + 4);
        let records_length = u32::decode(&mut buf)? as usize;
        Varint::decode(&mut buf)?;
        u8::decode(&mut buf)?;
        Varint::decode(&mut buf)?;
        Varint::decode(&mut buf)?;
        CompactString::decode(&mut buf)?;
        Varint::decode(&mut buf)?;
        let mut topic = Topic::decode(&mut buf)?;
        Varint::decode(&mut buf)?;
        for _ in 1..records_length {
            Varint::decode(&mut buf)?;
            u8::decode(&mut buf)?;
            Varint::decode(&mut buf)?;
            Varint::decode(&mut buf)?;
            CompactString::decode(&mut buf)?;
            Varint::decode(&mut buf)?;
            let partition = Partition::decode(&mut buf)?;
            topic.partitions.data.push(partition);
            Varint::decode(&mut buf)?;
        }
        topics.push(topic);
    }
    Ok(topics)
}

pub fn read_messages(topic_name: &str, partition_index: u32) -> Result<Vec<u8>> {
    let data = fs::read(format!(
        "/tmp/kraft-combined-logs/{}-{}/00000000000000000000.log",
        topic_name, partition_index
    ))?;
    Ok(data)
}
