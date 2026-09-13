//! Decode a bounded base64 image data URI.
use super::*;
pub(super) fn bytes(
    uri: &str,
    declared: Option<String>,
) -> Result<(Vec<u8>, Option<String>), String> {
    let (header, payload) = uri
        .split_once(',')
        .ok_or("gltf: malformed image data URI")?;
    let mime = header
        .strip_prefix("data:")
        .and_then(|v| v.strip_suffix(";base64"))
        .ok_or("gltf: image data URI must be base64")?;
    if payload.len() > MAX_ENCODED * 4 / 3 + 4 {
        return Err("gltf: encoded image exceeds 16 MiB".into());
    }
    if declared.as_deref().is_some_and(|m| m != mime) {
        return Err("gltf: conflicting image MIME types".into());
    }
    let bytes =
        crate::system::base64_decode_bytes(payload).map_err(|e| format!("gltf image: {e}"))?;
    if bytes.len() > MAX_ENCODED {
        return Err("gltf: encoded image exceeds 16 MiB".into());
    }
    Ok((bytes, Some(mime.into())))
}
