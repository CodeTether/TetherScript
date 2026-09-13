//! Core glTF metallic-roughness material parameters and texture channels.
use super::{json::*, Asset};
use crate::value::Value;
mod alpha;
mod parse;
pub(in crate::gpu) use alpha::Alpha;
mod texture;
#[derive(Clone, Debug, PartialEq)]
pub(in crate::gpu) struct Material {
    pub base: [f32; 4],
    pub metallic: f32,
    pub roughness: f32,
    pub emissive: [f32; 3],
    pub normal_scale: f32,
    pub occlusion: f32,
    pub unlit: bool,
    pub double_sided: bool,
    pub alpha: Alpha,
    pub alpha_cutoff: f32,
    pub textures: [Option<usize>; 5],
}
pub(super) fn load(asset: &Asset, primitive: &Value) -> Result<Material, String> {
    let id = field(primitive, "material");
    let value = if matches!(id, Value::Nil) {
        Value::Nil
    } else {
        item(&asset.root, "materials", index(&id, "material")?)?
    };
    parse::material(&value)
}

#[cfg(test)]
mod tests;
