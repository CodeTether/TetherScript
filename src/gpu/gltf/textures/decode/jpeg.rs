//! Bounded 8-bit RGB/grayscale JPEG decoding; CMYK is not a glTF sRGB image.
use super::*;
use jpeg_decoder::{Decoder, PixelFormat};
pub(super) fn decode(
    bytes: &[u8],
    sampler: Sampler,
    budget: usize,
) -> Result<(Texture, usize), String> {
    let mut decoder = Decoder::new(std::io::Cursor::new(bytes));
    decoder.set_max_decoding_buffer_size(64 * 1024 * 1024);
    decoder
        .read_info()
        .map_err(|e| format!("gltf: JPEG header: {e}"))?;
    let info = decoder.info().ok_or("gltf: missing JPEG dimensions")?;
    let (width, height) = (u32::from(info.width), u32::from(info.height));
    let (levels, cost) = dimensions(width, height, sampler.mip, budget)?;
    let channels = match info.pixel_format {
        PixelFormat::L8 => 1,
        PixelFormat::RGB24 => 3,
        _ => return Err("gltf: JPEG textures must be 8-bit RGB or grayscale".into()),
    };
    let decoded = decoder
        .decode()
        .map_err(|e| format!("gltf: JPEG decode: {e}"))?;
    let pixels = rgba::expand(&decoded, channels, width, height)?;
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
