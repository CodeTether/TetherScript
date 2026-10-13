//! Byte-level RGBE fixtures independent of the production decoder.
use super::*;
use std::{cell::RefCell, collections::HashMap, rc::Rc};
pub(super) fn options(bytes: &[u8]) -> Value {
    Value::Map(Rc::new(RefCell::new(HashMap::from([(
        "environment".into(),
        Value::Bytes(Rc::new(RefCell::new(bytes.to_vec()))),
    )]))))
}
pub(super) fn flat(width: usize, pixel: [u8; 4]) -> Vec<u8> {
    let mut bytes = format!("#?RADIANCE\nFORMAT=32-bit_rle_rgbe\n\n-Y 1 +X {width}\n").into_bytes();
    for _ in 0..width {
        bytes.extend_from_slice(&pixel);
    }
    bytes
}
pub(super) fn rle(width: usize, pixel: [u8; 4]) -> Vec<u8> {
    let mut bytes = format!("#?RADIANCE\nFORMAT=32-bit_rle_rgbe\n\n-Y 1 +X {width}\n").into_bytes();
    bytes.extend_from_slice(&[2, 2, 0, width as u8]);
    for c in pixel {
        bytes.extend_from_slice(&[128 + width as u8, c]);
    }
    bytes
}
