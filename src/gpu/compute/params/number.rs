//! The numeric boundary is finite binary32, not exact integer arithmetic.
use crate::value::Value;
pub(super) fn convert(value: &Value, name: &str, index: usize) -> Result<f32, String> {
    let number = match value {
        Value::Int(n) => *n as f32,
        Value::Float(n) => *n as f32,
        other => {
            return Err(format!(
                "gpu.vector_add: {name}[{index}] must be int or float, got {}",
                other.type_name()
            ))
        }
    };
    if !number.is_finite() {
        return Err(format!(
            "gpu.vector_add: {name}[{index}] must fit finite f32"
        ));
    }
    Ok(number)
}
