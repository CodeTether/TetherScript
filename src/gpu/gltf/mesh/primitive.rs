//! Attribute schemas and optional index/color accessors.
use super::*;
pub(super) struct Data<'a> {
    pub positions: Accessor<'a>,
    pub indices: Option<Accessor<'a>>,
    pub colors: Option<Accessor<'a>>,
    pub count: usize,
    pub normals: Option<Accessor<'a>>,
    pub tangents: Option<Accessor<'a>>,
}
impl<'a> Data<'a> {
    pub(super) fn new(asset: &'a Asset, p: &Value) -> Result<Self, String> {
        if optional(p, "mode", 4)? != 4 {
            return Err("gltf: only TRIANGLES primitives are supported".into());
        }
        if !list(&field(p, "targets"), "targets")?.is_empty() {
            return Err("gltf: morph targets are not supported".into());
        }
        let attrs = field(p, "attributes");
        let positions = Accessor::new(asset, index(&field(&attrs, "POSITION"), "POSITION")?)?;
        if positions.kind != 5126 || positions.components != 3 {
            return Err("gltf: POSITION must be FLOAT VEC3".into());
        }
        let indices = optional_accessor(asset, field(p, "indices"), "indices")?;
        if indices.as_ref().is_some_and(|a| a.components != 1) {
            return Err("gltf: indices must be SCALAR".into());
        }
        let colors = optional_accessor(asset, field(&attrs, "COLOR_0"), "COLOR_0")?;
        if colors.as_ref().is_some_and(|a| {
            !(3..=4).contains(&a.components)
                || a.count != positions.count
                || (!matches!(a.kind, 5126) && (!matches!(a.kind, 5121 | 5123) || !a.normalized))
        }) {
            return Err("gltf: COLOR_0 must match positions with VEC3/VEC4 values".into());
        }
        let (normals, tangents) = attributes::frame(asset, &attrs, positions.count)?;
        let count = indices.as_ref().map_or(positions.count, |a| a.count);
        Ok(Self {
            positions,
            indices,
            colors,
            count,
            normals,
            tangents,
        })
    }
}
