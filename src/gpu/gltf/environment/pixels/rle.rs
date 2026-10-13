//! Each new-style Radiance RLE channel must fill exactly one scanline.
use super::*;
pub(super) fn row(
    bytes: &[u8],
    offset: &mut usize,
    width: usize,
    out: &mut Vec<[f32; 4]>,
) -> Result<(), String> {
    let header = bytes
        .get(*offset..*offset + 4)
        .ok_or("gltf: truncated HDR RLE header")?;
    *offset += 4;
    if header[..2] != [2, 2] || usize::from(u16::from_be_bytes([header[2], header[3]])) != width {
        return Err("gltf: HDR RLE scanline width mismatch".into());
    }
    let mut row = vec![[0u8; 4]; width];
    for channel in 0..4 {
        let mut x = 0;
        while x < width {
            let code = *bytes.get(*offset).ok_or("gltf: truncated HDR RLE packet")?;
            *offset += 1;
            let count = if code > 128 {
                usize::from(code) - 128
            } else {
                usize::from(code)
            };
            if count == 0 || count > width - x {
                return Err("gltf: HDR RLE run exceeds scanline".into());
            }
            if code > 128 {
                let value = *bytes.get(*offset).ok_or("gltf: truncated HDR RLE value")?;
                *offset += 1;
                for pixel in &mut row[x..x + count] {
                    pixel[channel] = value;
                }
            } else {
                let values = bytes
                    .get(*offset..*offset + count)
                    .ok_or("gltf: truncated HDR RLE literal")?;
                *offset += count;
                for (pixel, value) in row[x..x + count].iter_mut().zip(values) {
                    pixel[channel] = *value;
                }
            }
            x += count;
        }
    }
    for pixel in row {
        out.push(rgbe::color(pixel)?);
    }
    Ok(())
}
