//! Optional normal/tangent streams use finite FLOAT vectors matching POSITION.
use super::*;
pub(super) fn frame<'a>(
    asset: &'a Asset,
    attrs: &Value,
    count: usize,
) -> Result<(Option<Accessor<'a>>, Option<Accessor<'a>>), String> {
    let normals = optional_accessor(asset, field(attrs, "NORMAL"), "NORMAL")?;
    let tangents = optional_accessor(asset, field(attrs, "TANGENT"), "TANGENT")?;
    if normals
        .as_ref()
        .is_some_and(|a| a.kind != 5126 || a.components != 3 || a.count != count)
    {
        return Err("gltf: NORMAL must be FLOAT VEC3 matching POSITION".into());
    }
    if tangents
        .as_ref()
        .is_some_and(|a| a.kind != 5126 || a.components != 4 || a.count != count)
        || tangents.is_some() && normals.is_none()
    {
        return Err(
            "gltf: TANGENT must be FLOAT VEC4 matching POSITION and requires NORMAL".into(),
        );
    }
    Ok((normals, tangents))
}
