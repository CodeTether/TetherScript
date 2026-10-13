//! Radiance RGBE expands to finite linear RGBA32, with an explicit radiance bound.
pub(super) fn color(pixel: [u8; 4]) -> Result<[f32; 4], String> {
    if pixel[3] == 0 {
        return Ok([0., 0., 0., 1.]);
    }
    let scale = 2.0f32.powi(i32::from(pixel[3]) - 136);
    let rgb = [
        f32::from(pixel[0]) * scale,
        f32::from(pixel[1]) * scale,
        f32::from(pixel[2]) * scale,
    ];
    if rgb.iter().any(|v| !v.is_finite() || *v > 65504.) {
        return Err("gltf: HDR radiance must be finite and at most 65504".into());
    }
    Ok([rgb[0], rgb[1], rgb[2], 1.])
}
