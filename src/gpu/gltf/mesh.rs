//! Expand validated triangle primitives into bounded world-space geometry.
use super::{accessor::Accessor, json::*, material, matrix, Asset, Triangle};
use crate::value::Value;
mod corners;
mod optional;
mod primitive;
mod uv;
use optional::optional_accessor;
pub(super) fn append(
    asset: &Asset,
    id: usize,
    world: matrix::Matrix,
    out: &mut Vec<Triangle>,
) -> Result<(), String> {
    let mesh = item(&asset.root, "meshes", id)?;
    for primitive in list(&field(&mesh, "primitives"), "primitives")? {
        let data = primitive::Data::new(asset, &primitive)?;
        if data.count % 3 != 0 || data.count / 3 > asset.maximum.saturating_sub(out.len()) {
            return Err("gltf: triangle count invalid or exceeds grant".into());
        }
        let texture = material::texture(asset, &primitive)?;
        let uv = uv::accessor(asset, &primitive, data.positions.count, texture.is_some())?;
        let (base, unlit) = material::color(asset, &primitive)?;
        for start in (0..data.count).step_by(3) {
            let mut triangle = Triangle {
                points: [[0.; 3]; 3],
                colors: [base; 3],
                unlit,
                texture,
                uv: [[0.; 2]; 3],
            };
            corners::fill(&mut triangle, &data, &uv, world, start)?;
            out.push(triangle);
        }
    }
    Ok(())
}
