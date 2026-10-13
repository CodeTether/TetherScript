//! Bounded glTF 2.0/GLB static-scene loading, without ambient URI fetching.
mod accessor;
mod buffers;
mod camera;
mod component;
mod container;
mod depth;
pub(in crate::gpu) mod environment;
mod json;
pub(in crate::gpu) mod lighting;
pub(in crate::gpu) mod material;
mod matrix;
mod mesh;
mod scene;
pub(in crate::gpu) mod textures;
mod transform;
use crate::value::Value;
mod geometry;
use geometry::Triangle;
pub(super) use geometry::{Batch, Model, Vertex};
struct Asset {
    root: Value,
    buffers: Vec<Vec<u8>>,
    maximum: usize,
}
pub(super) fn load(
    data: &Value,
    options: &Value,
    maximum: usize,
    texture_budget: usize,
) -> Result<Model, String> {
    let (root, bin) = container::parse(data)?;
    let asset = Asset {
        buffers: buffers::load(&root, bin, options)?,
        root,
        maximum,
    };
    let mut triangles = scene::load(&asset)?;
    let textures = textures::load(&asset, &mut triangles, options, texture_budget)?;
    camera::project(triangles, options, textures)
}

#[cfg(test)]
mod tests;
