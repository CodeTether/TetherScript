//! Decode bounded flat or new scanline-RLE RGBE; reject legacy run markers.
use super::rgbe;
mod rle;
pub(super) fn decode(bytes: &[u8], width: usize, height: usize) -> Result<Vec<[f32; 4]>, String> {
    let mut out = Vec::with_capacity(width * height);
    let mut offset = 0;
    let encoded = width >= 8
        && bytes
            .get(..4)
            .is_some_and(|b| b[0] == 2 && b[1] == 2 && b[2] & 128 == 0);
    for _ in 0..height {
        if encoded {
            rle::row(bytes, &mut offset, width, &mut out)?;
        } else {
            for _ in 0..width {
                let raw = bytes
                    .get(offset..offset + 4)
                    .ok_or("gltf: truncated HDR pixels")?;
                offset += 4;
                if raw[..3] == [1, 1, 1] {
                    return Err("gltf: legacy HDR RLE is unsupported".into());
                }
                out.push(rgbe::color(raw.try_into().unwrap())?);
            }
        }
    }
    if bytes[offset..].iter().any(|b| !b.is_ascii_whitespace()) {
        return Err("gltf: trailing HDR pixel data".into());
    }
    Ok(out)
}
