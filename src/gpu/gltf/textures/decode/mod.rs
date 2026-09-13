//! PNG/JPEG codecs are opt-in and checked before full pixel allocation.
mod dimensions;
mod jpeg;
mod png;
mod png_channels;
mod rgba;
use super::*;
use dimensions::check as dimensions;
pub(super) fn image(
    bytes: &[u8],
    mime: Option<&str>,
    sampler: Sampler,
    budget: usize,
) -> Result<(Texture, usize), String> {
    let detected = if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        "image/png"
    } else if bytes.starts_with(&[255, 216]) {
        "image/jpeg"
    } else {
        return Err("gltf: unsupported image encoding (PNG/JPEG required)".into());
    };
    if mime.is_some_and(|value| value != detected) {
        return Err("gltf: image MIME type does not match encoded data".into());
    }
    if detected == "image/png" {
        png::decode(bytes, sampler, budget)
    } else {
        jpeg::decode(bytes, sampler, budget)
    }
}
