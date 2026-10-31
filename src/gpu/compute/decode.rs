//! Convert GPU output only; never perform the arithmetic on the host.
use crate::value::Value;
pub(super) fn values(bytes: &[u8]) -> Result<Vec<Value>, String> {
    bytes
        .chunks_exact(4)
        .enumerate()
        .map(|(index, word)| {
            let value = f32::from_ne_bytes(word.try_into().unwrap());
            if !value.is_finite() {
                return Err(format!(
                    "gpu.vector_add: result[{index}] is not finite f32 (overflow)"
                ));
            }
            Ok(Value::Float(f64::from(value)))
        })
        .collect()
}
