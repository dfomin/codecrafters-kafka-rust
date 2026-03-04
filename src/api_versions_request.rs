use crate::protocol::Decode;

pub struct ApiVersionsRequest {}

impl Decode for ApiVersionsRequest {
    fn decode<B: bytes::Buf>(_buf: &mut B) -> anyhow::Result<Self> {
        Ok(Self {})
    }
}
