//! Validate the language request before GPU access; return PNG and explicit metadata.
use super::*;
mod options;
mod params;
mod result;
use crate::value::Value;
pub(in crate::gpu) fn invoke(
    authority: &crate::gpu::GpuAuthority,
    args: &[Value],
) -> Result<Value, String> {
    let [data, options] = args else {
        return Err("gpu.render_gltf: expected glTF data and an options map".into());
    };
    if !matches!(options, Value::Map(_)) {
        return Err("gpu.render_gltf: options must be a map".into());
    }
    let (width, height) = params::dimensions(authority, options)?;
    let maximum = (authority.max_words * 4 / 240).min(100_000);
    let environment =
        crate::gpu::gltf::environment::load(options, authority.max_environment_bytes)?;
    let mut model = crate::gpu::gltf::load(data, options, maximum, authority.max_texture_bytes)?;
    model.environment = environment;
    let rgba = draw(authority.device, &model, width as u32, height as u32)?;
    let image = crate::browser::RasterImage {
        width,
        height,
        pixels: rgba,
    };
    let png = crate::png::encode(&image);
    Ok(result::value(
        width,
        height,
        model.triangles,
        png,
        image.pixels,
        model.materials.iter().all(|m| m.unlit),
    ))
}
