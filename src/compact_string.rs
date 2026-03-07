use crate::protocol::{Decode, Encode};

pub struct CompactString {
    pub data: String,
}

impl Encode for CompactString {
    fn encode<B: bytes::BufMut>(&self, buf: &mut B) {
        let bytes = self.data.as_bytes();
        (bytes.len() as u8 + 1).encode(buf);
        buf.put_slice(bytes);
    }
}

impl Decode for CompactString {
    fn decode<B: bytes::Buf>(buf: &mut B) -> anyhow::Result<Self> {
        let size = u8::decode(buf)? as usize - 1;
        let data = buf.copy_to_bytes(size);
        Ok(Self {
            data: std::str::from_utf8(&data).unwrap().to_string(),
        })
    }
}
