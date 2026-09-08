//! Checked glTF JSON fields.
use super::*;
pub(in crate::gpu::gltf) fn field(value: &Value, name: &str) -> Value {
    match value {
        Value::Map(map) => map.borrow().get(name).cloned().unwrap_or(Value::Nil),
        _ => Value::Nil,
    }
}
pub(in crate::gpu::gltf) fn optional(
    value: &Value,
    name: &str,
    default: usize,
) -> Result<usize, String> {
    let v = field(value, name);
    if matches!(v, Value::Nil) {
        Ok(default)
    } else {
        index(&v, name)
    }
}
pub(in crate::gpu::gltf) fn text(value: &Value) -> Option<String> {
    if let Value::Str(s) = value {
        Some(s.to_string())
    } else {
        None
    }
}
