//! GLB framing and document limits, checked before allocating or opening a GPU.
use crate::value::Value;
mod glb;
use glb::glb;
pub(super) fn parse(data: &Value) -> Result<(Value, Option<Vec<u8>>), String> {
    let bytes = match data {
        Value::Str(s) if s.len() <= 16 * 1024 * 1024 => s.as_bytes().to_vec(),
        Value::Bytes(b) if b.borrow().len() <= 16 * 1024 * 1024 => b.borrow().clone(),
        Value::Str(_) | Value::Bytes(_) => return Err("gltf: document exceeds 16 MiB".into()),
        _ => return Err("gltf: expected JSON text or GLB bytes".into()),
    };
    let (json, bin) = if bytes.starts_with(b"glTF") {
        glb(&bytes)?
    } else {
        (bytes, None)
    };
    let text = std::str::from_utf8(&json).map_err(|_| "gltf: JSON chunk must be UTF-8")?;
    super::depth::check(text)?;
    let root = crate::json::parse_str(text.trim_end_matches([' ', '\0']))
        .map_err(|e| format!("gltf: {e}"))?;
    let version = super::json::field(&super::json::field(&root, "asset"), "version");
    if super::json::text(&version).as_deref() != Some("2.0") {
        return Err("gltf: asset.version must be 2.0".into());
    }
    Ok((root, bin))
}
