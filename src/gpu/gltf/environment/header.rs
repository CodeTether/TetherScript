//! Validate RGBE format, image orientation and dimensions before pixel allocation.
mod line;
mod resolution;
use line::line;
pub(super) fn read(bytes: &[u8]) -> Result<(u32, u32, usize), String> {
    let mut offset = 0;
    let signature = line(bytes, &mut offset)?;
    if signature != "#?RADIANCE" && signature != "#?RGBE" {
        return Err("gltf: environment requires Radiance HDR data, not a path or URL".into());
    }
    let mut format = false;
    loop {
        let text = line(bytes, &mut offset)?;
        if text.is_empty() {
            break;
        }
        if text.starts_with("COLORCORR=") || text.starts_with("PRIMARIES=") {
            return Err("gltf: HDR color correction/primaries metadata is unsupported".into());
        }
        if let Some(v) = text.strip_prefix("FORMAT=") {
            if v != "32-bit_rle_rgbe" {
                return Err("gltf: unsupported HDR FORMAT".into());
            }
            format = true;
        }
        if let Some(v) = text
            .strip_prefix("EXPOSURE=")
            .or_else(|| text.strip_prefix("GAMMA="))
        {
            if v.parse::<f32>().ok() != Some(1.) {
                return Err("gltf: non-unit HDR EXPOSURE/GAMMA metadata is unsupported".into());
            }
        }
    }
    if !format {
        return Err("gltf: HDR FORMAT=32-bit_rle_rgbe is required".into());
    }
    let (width, height) = resolution::parse(line(bytes, &mut offset)?)?;
    Ok((width, height, offset))
}
