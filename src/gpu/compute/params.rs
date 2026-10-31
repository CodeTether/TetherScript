//! Validate shapes and combined input/output budget before conversion/allocation.
use crate::value::Value;
mod number;

pub(super) fn encode(args: &[Value], maximum: usize) -> Result<(usize, Vec<u8>), String> {
    let [Value::List(left), Value::List(right)] = args else {
        return Err("gpu.vector_add: expected two numeric lists (left, right)".into());
    };
    let (left, right) = (left.borrow(), right.borrow());
    let count = left.len();
    if count != right.len() {
        return Err(format!(
            "gpu.vector_add: length mismatch: left {count}, right {}",
            right.len()
        ));
    }
    let words = count
        .checked_mul(3)
        .ok_or("gpu.vector_add: word count overflow")?;
    if words > maximum {
        return Err(format!(
            "gpu.vector_add: {words} input/output words exceed grant limit {maximum}"
        ));
    }
    let size = words
        .checked_mul(4)
        .ok_or("gpu.vector_add: byte count overflow")?;
    let mut bytes = Vec::with_capacity(size);
    for (name, values) in [("left", &*left), ("right", &*right)] {
        for (index, value) in values.iter().enumerate() {
            bytes.extend_from_slice(&number::convert(value, name, index)?.to_ne_bytes());
        }
    }
    bytes.resize(size, 0);
    Ok((count, bytes))
}
