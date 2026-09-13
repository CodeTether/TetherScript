//! Numeric material fields must be finite and within the glTF core ranges.
use super::*;
pub(super) fn unit(m: &Value, name: &str, default: f32) -> Result<f32, String> {
    let v = field(m, name);
    let n = if matches!(v, Value::Nil) {
        default
    } else {
        number(&v, name)?
    };
    if !(0.0..=1.0).contains(&n) {
        return Err(format!("gltf: {name} must be in 0..=1"));
    }
    Ok(n)
}
pub(super) fn scale(m: &Value) -> Result<f32, String> {
    match field(m, "scale") {
        Value::Nil => Ok(1.),
        v => number(&v, "normalTexture.scale"),
    }
}
pub(super) fn boolean(m: &Value, name: &str) -> Result<bool, String> {
    match field(m, name) {
        Value::Nil => Ok(false),
        Value::Bool(v) => Ok(v),
        _ => Err(format!("gltf: {name} must be boolean")),
    }
}
