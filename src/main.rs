use std::io::ErrorKind;

use anyhow::Result;
use bytes::BytesMut;
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::{TcpListener, TcpStream},
};

use crate::{
    api_versions_response::ApiVersionsResponse,
    protocol::{Decode, Encode},
    request::Request,
    response::{Response, ResponseBody, ResponseHeader},
};

pub mod api_versions_request;
pub mod api_versions_response;
pub mod protocol;
pub mod request;
pub mod response;

async fn handle_request(stream: &mut TcpStream) -> Result<bool> {
    let mut size_buf = [0u8; 4];
    match stream.read_exact(&mut size_buf).await {
        Ok(_) => (),
        Err(err) if err.kind() == ErrorKind::UnexpectedEof => {
            return Ok(true);
        }
        Err(err) => {
            return Err(err.into());
        }
    }
    let message_size = u32::from_be_bytes(size_buf) as usize;
    let mut buf = vec![0u8; message_size];
    stream.read_exact(&mut buf).await?;
    let mut slice = &buf[..];
    let request = Request::decode(&mut slice)?;

    let response_header = ResponseHeader {
        correlation_id: request.header.correlation_id,
    };
    let response_body = if request.header.request_api_version > 4 {
        ApiVersionsResponse::from_error(35)
    } else {
        ApiVersionsResponse::from_error(0)
    };

    let response = Response {
        header: response_header,
        body: ResponseBody::ApiVersions(response_body),
    };

    let mut buf = BytesMut::new();
    response.encode(&mut buf);

    let payload_len = (buf.len() - 4) as u32;
    buf[..4].copy_from_slice(&payload_len.to_be_bytes());

    stream.write_all(&buf).await?;

    Ok(false)
}

async fn handle_connection(mut stream: TcpStream) -> Result<()> {
    let mut close_connection = false;
    while !close_connection {
        close_connection = handle_request(&mut stream).await?;
    }
    Ok(())
}

#[tokio::main]
async fn main() -> Result<()> {
    let listener = TcpListener::bind("127.0.0.1:9092").await?;

    loop {
        let (stream, _) = listener.accept().await?;
        tokio::spawn(async move {
            handle_connection(stream)
                .await
                .expect("Connection handling should have no errors");
        });
    }
}
