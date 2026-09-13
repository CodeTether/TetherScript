//! Read a bounded image payload from a supplied glTF bufferView.
use super::*;
pub(super) fn bytes(
    asset: &Asset,
    view: Value,
    declared: Option<String>,
) -> Result<(Vec<u8>, Option<String>), String> {
    if declared.is_none() {
        return Err("gltf: bufferView image requires mimeType".into());
    }
    let view = item(
        &asset.root,
        "bufferViews",
        index(&view, "image.bufferView")?,
    )?;
    let buffer = asset
        .buffers
        .get(index(&field(&view, "buffer"), "image buffer")?)
        .ok_or("gltf: image buffer out of range")?;
    let offset = optional(&view, "byteOffset", 0)?;
    let length = index(&field(&view, "byteLength"), "image byteLength")?;
    if length > MAX_ENCODED {
        return Err("gltf: encoded image exceeds 16 MiB".into());
    }
    let end = offset
        .checked_add(length)
        .ok_or("gltf: image range overflow")?;
    Ok((
        buffer
            .get(offset..end)
            .ok_or("gltf: image bufferView out of bounds")?
            .to_vec(),
        declared,
    ))
}
