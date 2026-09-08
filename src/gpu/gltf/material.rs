//! Explicit base-color preview materials, with unsupported effects rejected.
use super::{json::*, Asset};
use crate::value::Value;
pub(super) fn color(asset: &Asset, primitive: &Value) -> Result<([f32; 4], bool), String> {
    let id = field(primitive, "material");
    if matches!(id, Value::Nil) {
        return Ok(([0.8, 0.8, 0.8, 1.], false));
    }
    let material = item(&asset.root, "materials", index(&id, "material")?)?;
    let pbr = field(&material, "pbrMetallicRoughness");
    if !matches!(field(&pbr, "baseColorTexture"), Value::Nil) {
        return Err("gltf: textured materials are not yet supported by base-color preview".into());
    }
    if text(&field(&material, "alphaMode")).is_some_and(|s| s != "OPAQUE") {
        return Err("gltf: transparent/masked materials are not yet supported".into());
    }
    for name in ["normalTexture", "occlusionTexture", "emissiveTexture"] {
        if !matches!(field(&material, name), Value::Nil) {
            return Err(format!(
                "gltf: {name} is not supported by base-color preview"
            ));
        }
    }
    if !matches!(field(&pbr, "metallicRoughnessTexture"), Value::Nil) {
        return Err("gltf: metallicRoughnessTexture is not supported".into());
    }
    let color = vector(&field(&pbr, "baseColorFactor"), [1.; 4], "baseColorFactor")?;
    if color.iter().any(|v| !(0.0..=1.0).contains(v)) {
        return Err("gltf: baseColorFactor must be in 0..=1".into());
    }
    Ok((
        color,
        !matches!(
            field(&field(&material, "extensions"), "KHR_materials_unlit"),
            Value::Nil
        ),
    ))
}
