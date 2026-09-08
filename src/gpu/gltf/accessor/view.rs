//! BufferView slicing with checked offsets and lengths.
use super::*;
pub(super) fn bytes<'a>(asset: &'a Asset, view: &Value) -> Result<&'a [u8], String> {
    let buffer = asset
        .buffers
        .get(index(&field(view, "buffer"), "bufferView.buffer")?)
        .ok_or("gltf: buffer index out of range")?;
    let start = optional(view, "byteOffset", 0)?;
    let length = index(&field(view, "byteLength"), "bufferView.byteLength")?;
    let end = start
        .checked_add(length)
        .ok_or("gltf: bufferView overflow")?;
    buffer
        .get(start..end)
        .ok_or_else(|| "gltf: bufferView out of bounds".into())
}
