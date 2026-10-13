//! CPU-side geometry, texture slots and contiguous draw ranges.
use super::textures;
pub(in crate::gpu) struct Model {
    pub vertices: Vec<Vertex>,
    pub triangles: usize,
    pub textures: Vec<textures::Texture>,
    pub batches: Vec<Batch>,
    pub materials: Vec<super::material::Material>,
    pub lighting: super::lighting::Lighting,
    pub environment: Option<super::environment::Environment>,
}
pub(in crate::gpu) struct Batch {
    pub first: u32,
    pub count: u32,
    pub material: usize,
}
pub(in crate::gpu) struct Vertex {
    pub position: [f32; 4],
    pub color: [f32; 4],
    pub uv: [f32; 2],
    pub world: [f32; 3],
    pub normal: [f32; 3],
    pub tangent: [f32; 4],
}
pub(super) struct Triangle {
    pub points: [[f32; 3]; 3],
    pub colors: [[f32; 4]; 3],
    pub material: super::material::Material,
    pub normals: [[f32; 3]; 3],
    pub tangents: [[f32; 4]; 3],
    pub uv: [[f32; 2]; 3],
}
