//! Camera selection and Vulkan zero-to-one perspective coordinates.
use super::*;
mod setup;
pub(super) struct View {
    pub(super) eye: [f32; 3],
    pub(super) forward: [f32; 3],
    right: [f32; 3],
    up: [f32; 3],
    scale: f32,
    aspect: f32,
    near: f32,
    far: f32,
}
impl View {
    pub(super) fn new(triangles: &[Triangle], options: &Value) -> Result<Self, String> {
        setup::create(triangles, options)
    }
    pub(super) fn project(&self, point: [f32; 3]) -> Result<[f32; 4], String> {
        let p = sub(point, self.eye);
        let z = dot(p, self.forward);
        let position = [
            dot(p, self.right) * self.scale / self.aspect,
            -dot(p, self.up) * self.scale,
            self.far / (self.far - self.near) * z - self.near * self.far / (self.far - self.near),
            z,
        ];
        if !position.iter().all(|v| v.is_finite()) {
            return Err("gltf: projection is non-finite".into());
        }
        Ok(position)
    }
}
