//! Bounded glTF 2.0/GLB static-scene loading, without ambient URI fetching.
mod accessor;
mod buffers;
mod camera;
mod component;
mod container;
mod depth;
mod json;
mod material;
mod matrix;
mod mesh;
mod scene;
mod transform;
use crate::value::Value;
pub(super) struct Model {
    pub vertices: Vec<Vertex>,
    pub triangles: usize,
}
pub(super) struct Vertex {
    pub position: [f32; 4],
    pub color: [f32; 4],
}
struct Asset {
    root: Value,
    buffers: Vec<Vec<u8>>,
    maximum: usize,
}
struct Triangle {
    points: [[f32; 3]; 3],
    colors: [[f32; 4]; 3],
    unlit: bool,
}
pub(super) fn load(data: &Value, options: &Value, maximum: usize) -> Result<Model, String> {
    let (root, bin) = container::parse(data)?;
    let asset = Asset {
        buffers: buffers::load(&root, bin, options)?,
        root,
        maximum,
    };
    let triangles = scene::load(&asset)?;
    camera::project(triangles, options)
}

#[cfg(test)]
mod tests;
