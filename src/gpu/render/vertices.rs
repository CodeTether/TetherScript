//! Upload CPU-transformed glTF positions/colors; GPU clips and rasterizes them.
use crate::gpu::{device::Device, gltf::Model, memory::Buffer};
use ash::vk;
pub(super) fn upload<'a>(device: &'a Device, model: &Model) -> Result<Buffer<'a>, String> {
    let mut bytes = Vec::with_capacity(model.vertices.len() * 80);
    for v in &model.vertices {
        for component in v
            .position
            .iter()
            .chain(&v.color)
            .chain(&v.uv)
            .chain(&v.world)
            .chain(&v.normal)
            .chain(&v.tangent)
        {
            bytes.extend_from_slice(&component.to_le_bytes());
        }
    }
    let buffer = Buffer::with_usage(device, bytes.len(), vk::BufferUsageFlags::VERTEX_BUFFER)?;
    buffer.write(&bytes)?;
    Ok(buffer)
}
