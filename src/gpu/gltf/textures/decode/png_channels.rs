//! Expanded PNG output channel counts.
use png_codec::ColorType;
pub(super) fn get(color: ColorType) -> Result<usize, String> {
    Ok(match color {
        ColorType::Grayscale => 1,
        ColorType::GrayscaleAlpha => 2,
        ColorType::Rgb => 3,
        ColorType::Rgba => 4,
        _ => return Err("gltf: unsupported PNG color layout".into()),
    })
}
