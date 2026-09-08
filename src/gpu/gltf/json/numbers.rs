//! Checked glTF JSON numbers.
use super::*;
pub(in crate::gpu::gltf) fn index(value: &Value, label: &str) -> Result<usize, String> {
    match value {
        Value::Int(n) => {
            usize::try_from(*n).map_err(|_| format!("gltf: {label} must be non-negative"))
        }
        _ => Err(format!("gltf: {label} must be an integer")),
    }
}
pub(in crate::gpu::gltf) fn number(value: &Value, label: &str) -> Result<f32, String> {
    let n = match value {
        Value::Int(n) => *n as f32,
        Value::Float(n) => *n as f32,
        _ => return Err(format!("gltf: {label} must be numeric")),
    };
    if n.is_finite() {
        Ok(n)
    } else {
        Err(format!("gltf: {label} must be finite"))
    }
}
pub(in crate::gpu::gltf) fn vector<const N: usize>(
    value: &Value,
    default: [f32; N],
    label: &str,
) -> Result<[f32; N], String> {
    if matches!(value, Value::Nil) {
        return Ok(default);
    }
    let values = list(value, label)?;
    if values.len() != N {
        return Err(format!("gltf: {label} needs {N} components"));
    }
    let mut out = default;
    for (i, v) in values.iter().enumerate() {
        out[i] = number(v, label)?;
    }
    Ok(out)
}
