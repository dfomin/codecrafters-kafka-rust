use crate::{
    protocol::{Decode, Encode},
    varint::Varint,
};

#[derive(Clone)]
pub struct CompactString {
    pub data: String,
}

impl From<&str> for CompactString {
    fn from(value: &str) -> Self {
        Self {
            data: value.to_string(),
        }
    }
}

impl Encode for CompactString {
    fn encode<B: bytes::BufMut>(&self, buf: &mut B) {
        let bytes = self.data.as_bytes();
        let length = Varint {
            value: (bytes.len() as i64 + 1),
        };
        length.encode(buf);
        buf.put_slice(bytes);
    }
}

impl Decode for CompactString {
    fn decode<B: bytes::Buf>(buf: &mut B) -> anyhow::Result<Self> {
        let mut size = Varint::decode(buf)?.value as usize;
        if size < 2 {
            return Ok(Self {
                data: String::new(),
            });
        }
        size -= 1;
        let data = buf.copy_to_bytes(size);
        let string = std::str::from_utf8(&data).unwrap().to_string();
        Ok(Self { data: string })
    }
}
