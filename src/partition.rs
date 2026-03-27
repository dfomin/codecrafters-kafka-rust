use crate::{
    compact_array::CompactArray,
    protocol::{Decode, Encode},
    varint::Varint,
};

#[derive(Clone)]
pub struct Partition {
    pub error_code: u16,
    pub partition_index: u32,
    pub leader_id: u32,
    pub leader_epoch: u32,
    pub replica_nodes: CompactArray<u8>,
    pub isr_nodes: CompactArray<u8>,
    pub eligible_leader_replicas: CompactArray<u8>,
    pub last_known_elr: CompactArray<u8>,
    pub offline_replicas: CompactArray<u8>,
    pub tag_buffer: u8,
}

impl Partition {
    pub fn from_error(error_code: u16) -> Self {
        Self {
            error_code: error_code,
            partition_index: 0,
            leader_id: 0,
            leader_epoch: 0,
            replica_nodes: CompactArray { data: Vec::new() },
            isr_nodes: CompactArray { data: Vec::new() },
            eligible_leader_replicas: CompactArray { data: Vec::new() },
            last_known_elr: CompactArray { data: Vec::new() },
            offline_replicas: CompactArray { data: Vec::new() },
            tag_buffer: 0,
        }
    }
}

impl Encode for Partition {
    fn encode<B: bytes::BufMut>(&self, buf: &mut B) {
        self.error_code.encode(buf);
        self.partition_index.encode(buf);
        self.leader_id.encode(buf);
        self.leader_epoch.encode(buf);
        self.replica_nodes.encode(buf);
        self.isr_nodes.encode(buf);
        self.eligible_leader_replicas.encode(buf);
        self.last_known_elr.encode(buf);
        self.offline_replicas.encode(buf);
        self.tag_buffer.encode(buf);
    }
}

impl Decode for Partition {
    fn decode<B: bytes::Buf>(buf: &mut B) -> anyhow::Result<Self> {
        u8::decode(buf)?;
        u8::decode(buf)?;
        u8::decode(buf)?;
        let partition_index = u32::decode(buf)?;
        let _topic_id = u128::decode(buf)?;
        CompactArray::<u32>::decode(buf)?;
        CompactArray::<u32>::decode(buf)?;
        Varint::decode(buf)?;
        Varint::decode(buf)?;
        let leader_id = u32::decode(buf)?;
        let leader_epoch = u32::decode(buf)?;
        u32::decode(buf)?;
        CompactArray::<u128>::decode(buf)?;
        Varint::decode(buf)?;

        Ok(Self {
            error_code: 0,
            partition_index,
            leader_id,
            leader_epoch,
            replica_nodes: CompactArray { data: Vec::new() },
            isr_nodes: CompactArray { data: Vec::new() },
            eligible_leader_replicas: CompactArray { data: Vec::new() },
            last_known_elr: CompactArray { data: Vec::new() },
            offline_replicas: CompactArray { data: Vec::new() },
            tag_buffer: 0,
        })
    }
}
