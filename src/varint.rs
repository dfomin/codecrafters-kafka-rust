use crate::protocol::{Decode, Encode};

pub struct Varint {
    pub value: i64,
}

impl Encode for Varint {
    fn encode<B: bytes::BufMut>(&self, buf: &mut B) {
        let mut value = self.value;
        let mut bytes = vec![];
        while value > 0 {
            bytes.push((value & 0b01111111) as u8);
            value >>= 7;
        }
        if bytes.is_empty() {
            buf.put_u8(0);
        } else {
            let mut index = 0;
            while index < bytes.len() - 1 {
                buf.put_u8(bytes[index] | (1 << 7));
                index += 1;
            }
            buf.put_u8(bytes[index]);
        }
    }
}

impl Decode for Varint {
    fn decode<B: bytes::Buf>(buf: &mut B) -> anyhow::Result<Self> {
        let mut value = 0;
        let mut index = 0;
        loop {
            let byte = buf.get_i8() as i64;
            let mut new_value = byte & 0b01111111;
            new_value <<= 7 * index;
            value += new_value;
            if byte & (1 << 7) == 0 {
                break;
            }
            index += 1;
        }
        Ok(Self { value })
    }
}
