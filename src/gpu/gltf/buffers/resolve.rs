//! Resolve only supplied memory; copy at most the declared buffer size.
use super::*;
pub(super) fn resolve(uri: &str, options: &Value, size: usize) -> Result<Vec<u8>, String> {
    if uri.starts_with("data:") {
        let (header, payload) = uri.split_once(',').ok_or("gltf: malformed data URI")?;
        if !header.ends_with(";base64") || payload.len() > 24 * 1024 * 1024 {
            return Err("gltf: unsupported or oversized data URI".into());
        }
        return crate::system::base64_decode_bytes(payload).map_err(|e| format!("gltf: {e}"));
    }
    match field(&field(options,"buffers"),uri) {
        Value::Bytes(bytes) if bytes.borrow().len()<=16*1024*1024=>prefix(&bytes.borrow(),size,uri),
        Value::Str(bytes) if bytes.len()<=16*1024*1024=>prefix(bytes.as_bytes(),size,uri),
        _=>Err(format!("gltf: external buffer `{uri}` must be supplied as bytes in options.buffers (no ambient I/O)")),
    }
}

fn prefix(bytes: &[u8], size: usize, uri: &str) -> Result<Vec<u8>, String> {
    bytes
        .get(..size)
        .map(|b| b.to_vec())
        .ok_or_else(|| format!("gltf: external buffer {uri} shorter than byteLength"))
}
