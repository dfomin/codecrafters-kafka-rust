use crate::{protocol::Encode, varint::Varint};

#[derive(Clone)]
pub struct CompactRecord {
    pub data: Vec<u8>,
}

impl Encode for CompactRecord {
    fn encode<B: bytes::BufMut>(&self, buf: &mut B) {
        Varint {
            value: self.data.len() as i64 + 1,
        }
        .encode(buf);
        buf.put_slice(&self.data);
    }
}
