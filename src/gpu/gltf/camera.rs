//! Prepare clip/world coordinates; lighting and material evaluation run on the GPU.
use super::{json::*, matrix::*, Model, Triangle, Vertex};
use crate::value::Value;
mod batch;
mod bounds;
mod view;
pub(super) fn project(
    triangles: Vec<Triangle>,
    options: &Value,
    textures: Vec<super::textures::Texture>,
) -> Result<Model, String> {
    let view = view::View::new(&triangles, options)?;
    let lighting = super::lighting::Lighting::new(view.eye, options)?;
    let unlit = matches!(field(options, "unlit"), Value::Bool(true));
    let count = triangles.len();
    let mut vertices = Vec::with_capacity(count * 3);
    let mut batches = vec![];
    let mut materials = vec![];
    for mut t in triangles {
        t.material.unlit |= unlit;
        let slot = if let Some(i) = materials.iter().position(|m| m == &t.material) {
            i
        } else {
            if materials.len() >= 256 {
                return Err("gltf: rendered material count exceeds 256".into());
            }
            materials.push(t.material.clone());
            materials.len() - 1
        };
        batch::append(&mut batches, slot, vertices.len() as u32);
        for i in 0..3 {
            vertices.push(Vertex {
                position: view.project(t.points[i])?,
                color: t.colors[i],
                uv: t.uv[i],
                world: t.points[i],
                normal: t.normals[i],
                tangent: t.tangents[i],
            });
        }
    }
    Ok(Model {
        vertices,
        triangles: count,
        textures,
        batches,
        materials,
        lighting,
    })
}
