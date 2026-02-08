use std::{
    io::{Read, Write},
    net::{TcpListener, TcpStream},
};

use anyhow::{Error, Result};

fn handle_connection(mut stream: TcpStream) -> Result<()> {
    let mut buf = [0u8; 1024];
    let read_size = stream.read(&mut buf)?;
    let message_size = u32::from_be_bytes([buf[0], buf[1], buf[2], buf[3]]) as usize;
    if read_size != message_size + 4 {
        let error_message = format!(
            "Bytes read from stream: {}, expected message size: {}",
            read_size, message_size
        );
        return Err(Error::msg(error_message));
    }
    let _request_api_key = u16::from_be_bytes([buf[4], buf[5]]) as u32;
    let request_api_version = u16::from_be_bytes([buf[6], buf[7]]) as u32;
    let correlation_id = u32::from_be_bytes([buf[8], buf[9], buf[10], buf[11]]);
    stream.write_all(&0i32.to_be_bytes())?;
    stream.write_all(&correlation_id.to_be_bytes())?;
    if request_api_version > 4 {
        stream.write_all(&35u16.to_be_bytes())?;
    }
    Ok(())
}

fn main() -> Result<()> {
    let listener = TcpListener::bind("127.0.0.1:9092").unwrap();

    for stream in listener.incoming() {
        match stream {
            Ok(stream) => handle_connection(stream)?,
            Err(e) => {
                println!("error: {}", e);
            }
        }
    }

    Ok(())
}
