use anyhow::Result;

use crate::{api_versions_request::ApiVersionsRequest, protocol::Decode};

pub struct RequestHeader {
    pub request_api_key: u16,
    pub request_api_version: u16,
    pub correlation_id: u32,
}

pub enum RequestBody {
    ApiVersions(ApiVersionsRequest),
}

pub struct Request {
    pub header: RequestHeader,
    pub body: RequestBody,
}

impl Decode for Request {
    fn decode<B: bytes::Buf>(buf: &mut B) -> Result<Self> {
        let request_api_key = buf.get_u16();
        let request_api_version = buf.get_u16();
        let correlation_id = buf.get_u32();
        let request_header = RequestHeader {
            request_api_key,
            request_api_version,
            correlation_id,
        };
        let request_body = match request_api_key {
            _ => RequestBody::ApiVersions(ApiVersionsRequest::new()),
        };
        Ok(Request {
            header: request_header,
            body: request_body,
        })
    }
}
