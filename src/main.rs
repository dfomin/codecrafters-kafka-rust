use std::{
    io::{Read, Write},
    net::{TcpListener, TcpStream},
};

use anyhow::Result;

fn handle_connection(mut stream: TcpStream) -> Result<()> {
    let mut buf = [0u8; 1024];
    stream.read(&mut buf)?;
    stream.write_all(&0i32.to_be_bytes())?;
    stream.write_all(&buf[8..12])?;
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
