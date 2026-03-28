use crate::{
    compact_array::CompactArray, compact_string::CompactString,
    produce_request::ProduceTopicRequest, protocol::Encode,
};

#[derive(Clone)]
struct ProducePartitionResponse {
    partition_index: u32,
    error_code: u16,
    base_offset: i64,
    log_append_time: i64,
    log_start_offset: i64,
    record_error: CompactArray<u8>,
    error_message: u8,
    tag_buffer: u8,
}

impl ProducePartitionResponse {
    fn from(partition_index: u32, error_code: u16) -> Self {
        Self {
            partition_index,
            error_code,
            base_offset: if error_code == 0 { 0 } else { -1 },
            log_append_time: -1,
            log_start_offset: if error_code == 0 { 0 } else { -1 },
            record_error: CompactArray { data: Vec::new() },
            error_message: 0,
            tag_buffer: 0,
        }
    }
}

impl Encode for ProducePartitionResponse {
    fn encode<B: bytes::BufMut>(&self, buf: &mut B) {
        self.partition_index.encode(buf);
        self.error_code.encode(buf);
        self.base_offset.encode(buf);
        self.log_append_time.encode(buf);
        self.log_start_offset.encode(buf);
        self.record_error.encode(buf);
        self.error_message.encode(buf);
        self.tag_buffer.encode(buf);
    }
}

#[derive(Clone)]
struct ProduceTopicResponse {
    topic_name: CompactString,
    partitions: CompactArray<ProducePartitionResponse>,
    tag_buffer: u8,
}

impl Encode for ProduceTopicResponse {
    fn encode<B: bytes::BufMut>(&self, buf: &mut B) {
        self.topic_name.encode(buf);
        self.partitions.encode(buf);
        self.tag_buffer.encode(buf);
    }
}

pub struct ProduceResponse {
    topics: CompactArray<ProduceTopicResponse>,
    throttle_time_ms: u32,
    tag_buffer: u8,
}

impl ProduceResponse {
    pub fn from(topics: &[(ProduceTopicRequest, Vec<bool>)]) -> Self {
        let topics = topics
            .iter()
            .map(|(topic, correct)| ProduceTopicResponse {
                topic_name: topic.name.clone(),
                partitions: CompactArray {
                    data: topic
                        .partitions
                        .data
                        .iter()
                        .zip(correct)
                        .map(|(p, cor)| {
                            ProducePartitionResponse::from(
                                p.partition_index,
                                if *cor { 0 } else { 3 },
                            )
                        })
                        .collect(),
                },
                tag_buffer: 0,
            })
            .collect();
        Self {
            topics: CompactArray { data: topics },
            throttle_time_ms: 0,
            tag_buffer: 0,
        }
    }
}

impl Encode for ProduceResponse {
    fn encode<B: bytes::BufMut>(&self, buf: &mut B) {
        self.topics.encode(buf);
        self.throttle_time_ms.encode(buf);
        self.tag_buffer.encode(buf);
    }
}
