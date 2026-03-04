use crate::protocol::{Decode, Encode};

pub struct KafkaString {
    data: String,
}

impl Encode for KafkaString {
    fn encode<B: bytes::BufMut>(&self, buf: &mut B) {
        let data = self.data.as_bytes();
        (data.len() as u16).encode(buf);
        buf.put_slice(data);
    }
}

impl Decode for KafkaString {
    fn decode<B: bytes::Buf>(buf: &mut B) -> anyhow::Result<Self> {
        let size = u16::decode(buf)? as usize;
        let data = buf.copy_to_bytes(size);
        Ok(Self {
            data: std::str::from_utf8(&data).unwrap().to_string(),
        })
    }
}
