//! Core glTF coverage modes; alphaCutoff is nonnegative, not clamped to one.
use super::*;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::gpu) enum Alpha {
    Opaque,
    Mask,
    Blend,
}
pub(super) fn parse(m: &Value) -> Result<(Alpha, f32), String> {
    let mode = match field(m, "alphaMode") {
        Value::Nil => Alpha::Opaque,
        Value::Str(s) => match s.as_str() {
            "OPAQUE" => Alpha::Opaque,
            "MASK" => Alpha::Mask,
            "BLEND" => Alpha::Blend,
            _ => return Err(format!("gltf: unsupported alphaMode `{s}`")),
        },
        _ => return Err("gltf: alphaMode must be OPAQUE, MASK or BLEND".into()),
    };
    let cutoff = match field(m, "alphaCutoff") {
        Value::Nil => 0.5,
        value => number(&value, "alphaCutoff")?,
    };
    if cutoff < 0.0 {
        return Err("gltf: alphaCutoff must be non-negative".into());
    }
    Ok((mode, cutoff))
}
