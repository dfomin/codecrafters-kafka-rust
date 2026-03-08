use crate::protocol::Decode;

pub struct FetchRequest {}

impl Decode for FetchRequest {
    fn decode<B: bytes::Buf>(buf: &mut B) -> anyhow::Result<Self> {
        Ok(Self {})
    }
}
