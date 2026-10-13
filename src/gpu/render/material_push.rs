//! Explicit 112-byte push-constant packing; no Rust struct-layout assumptions.
use crate::gpu::{
    gltf::{lighting::Lighting, material::Material},
    transfer::Transfer,
};
use ash::vk;
pub(super) const SIZE: u32 = 112;
pub(super) fn write(t: &Transfer<'_>, layout: vk::PipelineLayout, m: &Material, l: &Lighting) {
    let vectors = [
        // Layout matches the fixed GLSL push-constant block.
        [l.eye[0], l.eye[1], l.eye[2], l.exposure],
        [l.direction[0], l.direction[1], l.direction[2], l.intensity],
        [l.color[0], l.color[1], l.color[2], l.ambient],
        [m.emissive[0], m.emissive[1], m.emissive[2], m.normal_scale],
        [
            m.metallic,
            m.roughness,
            m.occlusion,
            if m.unlit { 1. } else { 0. },
        ],
        [
            if m.textures[2].is_some() { 1. } else { 0. },
            if m.double_sided { 1. } else { 0. },
            match m.alpha {
                crate::gpu::gltf::material::Alpha::Opaque => 0.,
                crate::gpu::gltf::material::Alpha::Mask => 1.,
                crate::gpu::gltf::material::Alpha::Blend => 2.,
            },
            m.alpha_cutoff,
        ],
        l.environment,
    ];
    let mut bytes = [0u8; SIZE as usize];
    for (i, value) in vectors.iter().flatten().enumerate() {
        bytes[i * 4..i * 4 + 4].copy_from_slice(&value.to_ne_bytes());
    }
    unsafe {
        t.device.raw.cmd_push_constants(
            t.command,
            layout,
            vk::ShaderStageFlags::FRAGMENT,
            0,
            &bytes,
        );
    }
}
