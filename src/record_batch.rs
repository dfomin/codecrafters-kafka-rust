use crate::protocol::{Decode, Encode};

#[derive(Clone)]
pub struct RecordBatch {
    pub base_offset: i64,
    pub batch_length: i32,
    pub data: Vec<u8>,
}

impl Encode for RecordBatch {
    fn encode<B: bytes::BufMut>(&self, buf: &mut B) {
        self.base_offset.encode(buf);
        self.batch_length.encode(buf);
        buf.put_slice(&self.data);
    }
}

impl Decode for RecordBatch {
    fn decode<B: bytes::Buf>(buf: &mut B) -> anyhow::Result<Self> {
        let base_offset = i64::decode(buf)?;
        let batch_length = i32::decode(buf)?;
        let mut data = vec![0; batch_length as usize];
        buf.copy_to_slice(&mut data);
        Ok(Self {
            base_offset,
            batch_length,
            data,
        })
    }
}
