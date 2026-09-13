//! Expand validated triangle primitives into bounded world-space geometry.
use super::{accessor::Accessor, json::*, material, matrix, Asset, Triangle};
use crate::value::Value;
mod attributes;
mod corners;
mod frame;
mod normals;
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
    let normal_transform = normals::Transform::new(world)?;
    let mesh = item(&asset.root, "meshes", id)?;
    for primitive in list(&field(&mesh, "primitives"), "primitives")? {
        let data = primitive::Data::new(asset, &primitive)?;
        if data.count % 3 != 0 || data.count / 3 > asset.maximum.saturating_sub(out.len()) {
            return Err("gltf: triangle count invalid or exceeds grant".into());
        }
        let material = material::load(asset, &primitive)?;
        let uv = uv::accessor(
            asset,
            &primitive,
            data.positions.count,
            material.textures.iter().any(|v| v.is_some()),
        )?;
        for start in (0..data.count).step_by(3) {
            let mut triangle = Triangle {
                points: [[0.; 3]; 3],
                colors: [material.base; 3],
                material: material.clone(),
                normals: [[0.; 3]; 3],
                tangents: [[1., 0., 0., 1.]; 3],
                uv: [[0.; 2]; 3],
            };
            corners::fill(&mut triangle, &data, &uv, world, &normal_transform, start)?;
            out.push(triangle);
        }
    }
    Ok(())
}
