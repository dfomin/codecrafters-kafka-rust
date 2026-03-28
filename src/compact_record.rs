use crate::{
    protocol::{Decode, Encode},
    varint::Varint,
};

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

impl Decode for CompactRecord {
    fn decode<B: bytes::Buf>(buf: &mut B) -> anyhow::Result<Self> {
        let size = Varint::decode(buf)?;
        let mut data = vec![0; size.value as usize - 1];
        buf.copy_to_slice(&mut data);
        Ok(Self { data })
    }
}
