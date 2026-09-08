//! Expand validated triangle primitives into bounded world-space geometry.
use super::{accessor::Accessor, json::*, material, matrix, Asset, Triangle};
use crate::value::Value;
mod optional;
mod primitive;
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
        let (base, unlit) = material::color(asset, &primitive)?;
        for start in (0..data.count).step_by(3) {
            let mut triangle = Triangle {
                points: [[0.; 3]; 3],
                colors: [base; 3],
                unlit,
            };
            for corner in 0..3 {
                let id = if let Some(a) = &data.indices {
                    a.index(start + corner)?
                } else {
                    start + corner
                };
                let p = data.positions.values(id)?;
                triangle.points[corner] = matrix::point(world, [p[0], p[1], p[2]])?;
                if let Some(a) = &data.colors {
                    for (channel, v) in a.values(id)?.iter().enumerate() {
                        if !(0.0..=1.0).contains(v) {
                            return Err("gltf: COLOR_0 components must be in 0..=1".into());
                        }
                        triangle.colors[corner][channel] *= v;
                    }
                }
            }
            out.push(triangle);
        }
    }
    Ok(())
}
