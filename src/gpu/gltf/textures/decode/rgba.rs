//! Convert codec output into bounded RGBA8 without changing sRGB values.
pub(super) fn expand(
    input: &[u8],
    channels: usize,
    width: u32,
    height: u32,
) -> Result<Vec<u8>, String> {
    let pixels = width as usize * height as usize;
    if input.len() != pixels * channels {
        return Err("gltf: decoded image length mismatch".into());
    }
    let mut out = Vec::with_capacity(pixels * 4);
    for pixel in input.chunks_exact(channels) {
        let rgba = match channels {
            1 => [pixel[0], pixel[0], pixel[0], 255],
            2 => [pixel[0], pixel[0], pixel[0], pixel[1]],
            3 => [pixel[0], pixel[1], pixel[2], 255],
            4 => [pixel[0], pixel[1], pixel[2], pixel[3]],
            _ => return Err("gltf: unsupported decoded channel count".into()),
        };
        out.extend_from_slice(&rgba);
    }
    Ok(out)
}
