use anyhow::Result;
use bytes::{Buf, BufMut};

pub trait Encode {
    fn encode<B: BufMut>(&self, buf: &mut B);
}

pub trait Decode: Sized {
    fn decode<B: Buf>(buf: &mut B) -> Result<Self>;
}

impl Encode for u8 {
    fn encode<B: BufMut>(&self, buf: &mut B) {
        buf.put_u8(*self);
    }
}

impl Decode for u8 {
    fn decode<B: Buf>(buf: &mut B) -> Result<Self> {
        Ok(buf.get_u8())
    }
}

impl Encode for u16 {
    fn encode<B: BufMut>(&self, buf: &mut B) {
        buf.put_u16(*self);
    }
}

impl Decode for u16 {
    fn decode<B: Buf>(buf: &mut B) -> Result<Self> {
        Ok(buf.get_u16())
    }
}

impl Encode for u32 {
    fn encode<B: BufMut>(&self, buf: &mut B) {
        buf.put_u32(*self);
    }
}

impl Decode for u32 {
    fn decode<B: Buf>(buf: &mut B) -> Result<Self> {
        Ok(buf.get_u32())
    }
}

impl Encode for u64 {
    fn encode<B: BufMut>(&self, buf: &mut B) {
        buf.put_u64(*self);
    }
}

impl Decode for u64 {
    fn decode<B: Buf>(buf: &mut B) -> Result<Self> {
        Ok(buf.get_u64())
    }
}

impl Encode for u128 {
    fn encode<B: BufMut>(&self, buf: &mut B) {
        buf.put_u128(*self);
    }
}

impl Decode for u128 {
    fn decode<B: Buf>(buf: &mut B) -> Result<Self> {
        Ok(buf.get_u128())
    }
}

impl Encode for i8 {
    fn encode<B: BufMut>(&self, buf: &mut B) {
        buf.put_i8(*self);
    }
}

impl Decode for i8 {
    fn decode<B: Buf>(buf: &mut B) -> Result<Self> {
        Ok(buf.get_i8())
    }
}

impl Encode for i32 {
    fn encode<B: BufMut>(&self, buf: &mut B) {
        buf.put_i32(*self);
    }
}

impl Decode for i32 {
    fn decode<B: Buf>(buf: &mut B) -> Result<Self> {
        Ok(buf.get_i32())
    }
}

impl Encode for i64 {
    fn encode<B: BufMut>(&self, buf: &mut B) {
        buf.put_i64(*self);
    }
}

impl Decode for i64 {
    fn decode<B: Buf>(buf: &mut B) -> Result<Self> {
        Ok(buf.get_i64())
    }
}
