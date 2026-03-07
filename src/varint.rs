use crate::protocol::{Decode, Encode};

pub struct Varint {
    pub value: i64,
}

impl Encode for Varint {
    fn encode<B: bytes::BufMut>(&self, buf: &mut B) {
        buf.put_u8(self.value as u8);
    }
}

impl Decode for Varint {
    fn decode<B: bytes::Buf>(buf: &mut B) -> anyhow::Result<Self> {
        let value = buf.get_i8() as i64;
        Ok(Self { value })
    }
}
