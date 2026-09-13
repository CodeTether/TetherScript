//! CPU-side geometry, texture slots and contiguous draw ranges.
use super::textures;
pub(in crate::gpu) struct Model {
    pub vertices: Vec<Vertex>,
    pub triangles: usize,
    pub textures: Vec<textures::Texture>,
    pub batches: Vec<Batch>,
}
pub(in crate::gpu) struct Batch {
    pub first: u32,
    pub count: u32,
    pub texture: usize,
}
pub(in crate::gpu) struct Vertex {
    pub position: [f32; 4],
    pub color: [f32; 4],
    pub uv: [f32; 2],
}
pub(super) struct Triangle {
    pub points: [[f32; 3]; 3],
    pub colors: [[f32; 4]; 3],
    pub unlit: bool,
    pub texture: Option<usize>,
    pub uv: [[f32; 2]; 3],
}
