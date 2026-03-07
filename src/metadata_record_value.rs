use crate::protocol::Decode;

pub struct MetadataRecordValue {
    name: String,
    uuid: u128,
}

impl Decode for MetadataRecordValue {
    fn decode<B: bytes::Buf>(buf: &mut B) -> anyhow::Result<Self> {
        todo!()
    }
}
