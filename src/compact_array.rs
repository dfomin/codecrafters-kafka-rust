use crate::{
    protocol::{Decode, Encode},
    varint::Varint,
};

#[derive(Clone)]
pub struct CompactArray<T: Clone> {
    pub data: Vec<T>,
}

impl<T: Encode + Clone> From<Vec<T>> for CompactArray<T> {
    fn from(value: Vec<T>) -> Self {
        Self { data: value }
    }
}

impl<T: Encode + Clone> Encode for CompactArray<T> {
    fn encode<B: bytes::BufMut>(&self, buf: &mut B) {
        (Varint {
            value: self.data.len() as i64 + 1,
        })
        .encode(buf);
        for value in &self.data {
            value.encode(buf);
        }
    }
}

impl<T: Decode + Clone> Decode for CompactArray<T> {
    fn decode<B: bytes::Buf>(buf: &mut B) -> anyhow::Result<Self> {
        let size = Varint::decode(buf)?.value as usize - 1;
        let mut data = Vec::new();
        for _ in 0..size {
            data.push(T::decode(buf)?);
        }
        Ok(Self { data })
    }
}
