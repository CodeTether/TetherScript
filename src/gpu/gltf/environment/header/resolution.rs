//! Only the supported top-to-bottom, left-to-right image orientation is accepted.
pub(super) fn parse(text: &str) -> Result<(u32, u32), String> {
    let resolution = text.split_whitespace().collect::<Vec<_>>();
    if resolution.len() != 4 || resolution[0] != "-Y" || resolution[2] != "+X" {
        return Err("gltf: HDR orientation must be -Y height +X width".into());
    }
    let height = resolution[1]
        .parse::<u32>()
        .map_err(|_| "gltf: invalid HDR height")?;
    let width = resolution[3]
        .parse::<u32>()
        .map_err(|_| "gltf: invalid HDR width")?;
    if width == 0 || height == 0 || width > 2048 || height > 1024 {
        return Err("gltf: HDR dimensions exceed 2048x1024 or are zero".into());
    }
    Ok((width, height))
}
