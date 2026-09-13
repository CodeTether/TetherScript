//! The first texture path supports TEXCOORD_0 base-color sampling only.
use super::*;
pub(in crate::gpu::gltf) fn texture(
    asset: &Asset,
    primitive: &Value,
) -> Result<Option<usize>, String> {
    let id = field(primitive, "material");
    if matches!(id, Value::Nil) {
        return Ok(None);
    }
    let material = item(&asset.root, "materials", index(&id, "material")?)?;
    let info = field(
        &field(&material, "pbrMetallicRoughness"),
        "baseColorTexture",
    );
    if matches!(info, Value::Nil) {
        return Ok(None);
    }
    if optional(&info, "texCoord", 0)? != 0 {
        return Err("gltf: base-color texture requires TEXCOORD_0".into());
    }
    if !matches!(field(&info, "extensions"), Value::Nil) {
        return Err("gltf: texture-info extensions are unsupported".into());
    }
    Ok(Some(index(
        &field(&info, "index"),
        "baseColorTexture.index",
    )?))
}
