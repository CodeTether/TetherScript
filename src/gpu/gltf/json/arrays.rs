//! Checked glTF JSON arrays.
use super::*;
pub(in crate::gpu::gltf) fn list(value: &Value, label: &str) -> Result<Vec<Value>, String> {
    match value {
        Value::List(v) => Ok(v.borrow().clone()),
        Value::Nil => Ok(vec![]),
        _ => Err(format!("gltf: {label} must be an array")),
    }
}
pub(in crate::gpu::gltf) fn item(
    root: &Value,
    field_name: &str,
    i: usize,
) -> Result<Value, String> {
    match field(root, field_name) {
        Value::List(values) => values
            .borrow()
            .get(i)
            .cloned()
            .ok_or_else(|| format!("gltf: {field_name}[{i}] out of range")),
        _ => Err(format!("gltf: missing array {field_name}")),
    }
}
