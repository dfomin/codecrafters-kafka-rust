use crate::{api_versions_response::ApiVersionsResponse, protocol::Encode};

pub struct ResponseHeader {
    pub correlation_id: u32,
}

pub enum ResponseBody {
    ApiVersions(ApiVersionsResponse),
}

pub struct Response {
    pub header: ResponseHeader,
    pub body: ResponseBody,
}

impl Encode for Response {
    fn encode<B: bytes::BufMut>(&self, buf: &mut B) {
        buf.put_u32(0);
        buf.put_u32(self.header.correlation_id);
        match &self.body {
            ResponseBody::ApiVersions(body) => {
                body.encode(buf);
            }
        }
    }
}
