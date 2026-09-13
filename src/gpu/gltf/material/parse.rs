//! Validate scalar ranges, flags and all five material texture bindings.
use super::*;
mod scalar;
pub(super) fn material(m: &Value) -> Result<Material, String> {
    let pbr = field(m, "pbrMetallicRoughness");
    if !matches!(field(m, "alphaMode"), Value::Nil)
        && text(&field(m, "alphaMode")).as_deref() != Some("OPAQUE")
    {
        return Err("gltf: transparent/masked materials remain unsupported".into());
    }
    let base = vector(&field(&pbr, "baseColorFactor"), [1.; 4], "baseColorFactor")?;
    let emissive = vector(&field(m, "emissiveFactor"), [0.; 3], "emissiveFactor")?;
    if base
        .iter()
        .chain(&emissive)
        .any(|v| !(0.0..=1.0).contains(v))
    {
        return Err("gltf: color/emissive factors must be in 0..=1".into());
    }
    let infos = [
        field(&pbr, "baseColorTexture"),
        field(&pbr, "metallicRoughnessTexture"),
        field(m, "normalTexture"),
        field(m, "occlusionTexture"),
        field(m, "emissiveTexture"),
    ];
    let mut textures = [None; 5];
    for (i, info) in infos.iter().enumerate() {
        textures[i] = texture::index_of(info)?;
    }
    Ok(Material {
        base,
        emissive,
        textures,
        metallic: scalar::unit(&pbr, "metallicFactor", 1.)?,
        roughness: scalar::unit(&pbr, "roughnessFactor", 1.)?,
        normal_scale: scalar::scale(&infos[2])?,
        occlusion: scalar::unit(&infos[3], "strength", 1.)?,
        unlit: !matches!(
            field(&field(m, "extensions"), "KHR_materials_unlit"),
            Value::Nil
        ),
        double_sided: scalar::boolean(m, "doubleSided")?,
    })
}
