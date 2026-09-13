//! Expanded 8-bit PNG pixels with decoder allocation limits and no APNG frames.
use super::*;
use png_codec::{Decoder, Limits, Transformations};
pub(super) fn decode(
    bytes: &[u8],
    sampler: Sampler,
    budget: usize,
) -> Result<(Texture, usize), String> {
    let mut decoder = Decoder::new_with_limits(
        std::io::Cursor::new(bytes),
        Limits {
            bytes: 64 * 1024 * 1024,
        },
    );
    decoder.set_transformations(Transformations::EXPAND | Transformations::STRIP_16);
    let mut reader = decoder
        .read_info()
        .map_err(|e| format!("gltf: PNG header: {e}"))?;
    if reader.info().animation_control.is_some() {
        return Err("gltf: animated PNG textures are unsupported".into());
    }
    let (width, height) = (reader.info().width, reader.info().height);
    let (levels, cost) = dimensions(width, height, sampler.mip, budget)?;
    let size = reader
        .output_buffer_size()
        .ok_or("gltf: PNG output size overflow")?;
    if size > width as usize * height as usize * 4 {
        return Err("gltf: unexpected PNG output layout".into());
    }
    let mut decoded = vec![0; size];
    let output = reader
        .next_frame(&mut decoded)
        .map_err(|e| format!("gltf: PNG decode: {e}"))?;
    reader
        .finish()
        .map_err(|e| format!("gltf: PNG finish: {e}"))?;
    let channels = super::png_channels::get(output.color_type)?;
    let pixels = rgba::expand(&decoded[..output.buffer_size()], channels, width, height)?;
    Ok((
        Texture {
            width,
            height,
            pixels,
            sampler,
            levels,
            srgb: true,
        },
        cost,
    ))
}
