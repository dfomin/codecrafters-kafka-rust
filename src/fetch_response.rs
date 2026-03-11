use crate::{compact_array::CompactArray, compact_record::CompactRecord, protocol::Encode};

#[derive(Clone)]
pub struct FetchResponsePartition {
    partition_index: u32,
    error_code: u16,
    high_watermark: u64,
    last_stable_offset: u64,
    log_start_offset: u64,
    aborted_transactions: CompactArray<u8>,
    preferred_read_replica: u32,
    records: CompactRecord,
    tag_buffer: u8,
}

impl Encode for FetchResponsePartition {
    fn encode<B: bytes::BufMut>(&self, buf: &mut B) {
        self.partition_index.encode(buf);
        self.error_code.encode(buf);
        self.high_watermark.encode(buf);
        self.last_stable_offset.encode(buf);
        self.log_start_offset.encode(buf);
        self.aborted_transactions.encode(buf);
        self.preferred_read_replica.encode(buf);
        self.records.encode(buf);
        self.tag_buffer.encode(buf);
    }
}

#[derive(Clone)]
pub struct FetchResponseTopic {
    topic_id: u128,
    partitions: CompactArray<FetchResponsePartition>,
    tag_buffer: u8,
}

impl Encode for FetchResponseTopic {
    fn encode<B: bytes::BufMut>(&self, buf: &mut B) {
        self.topic_id.encode(buf);
        self.partitions.encode(buf);
        self.tag_buffer.encode(buf);
    }
}

pub struct FetchResponse {
    throttle_time_ms: u32,
    error_code: u16,
    session_id: u32,
    topics: CompactArray<FetchResponseTopic>,
    tag_buffer: u8,
}

impl FetchResponse {
    pub fn from(topic_ids: &[(u128, Option<Vec<u8>>)]) -> Self {
        let topics: Vec<FetchResponseTopic> = topic_ids
            .into_iter()
            .map(|(topic_id, messages)| FetchResponseTopic {
                topic_id: *topic_id,
                partitions: vec![FetchResponsePartition {
                    partition_index: 0,
                    error_code: if messages.is_some() { 0 } else { 100 },
                    high_watermark: 0,
                    last_stable_offset: 0,
                    log_start_offset: 0,
                    aborted_transactions: CompactArray { data: Vec::new() },
                    preferred_read_replica: 0,
                    records: if messages.is_some() {
                        CompactRecord {
                            data: messages.as_ref().unwrap().clone(),
                        }
                    } else {
                        CompactRecord { data: Vec::new() }
                    },
                    tag_buffer: 0,
                }]
                .into(),
                tag_buffer: 0,
            })
            .collect();

        Self {
            throttle_time_ms: 0,
            error_code: 0,
            session_id: 0,
            topics: topics.into(),
            tag_buffer: 0,
        }
    }
}

impl Encode for FetchResponse {
    fn encode<B: bytes::BufMut>(&self, buf: &mut B) {
        self.throttle_time_ms.encode(buf);
        self.error_code.encode(buf);
        self.session_id.encode(buf);
        self.topics.encode(buf);
        self.tag_buffer.encode(buf);
    }
}
