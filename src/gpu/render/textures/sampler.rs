//! glTF filters and wrap modes map directly to Vulkan sampler state.
use super::*;
use crate::gpu::{
    gltf::textures::{Filter, Mip, Wrap},
    instance::failure,
};
pub(super) fn create(device: &Device, t: &Texture) -> Result<vk::Sampler, String> {
    let filter = |v| match v {
        Filter::Nearest => vk::Filter::NEAREST,
        Filter::Linear => vk::Filter::LINEAR,
    };
    let wrap = |v| match v {
        Wrap::Repeat => vk::SamplerAddressMode::REPEAT,
        Wrap::Clamp => vk::SamplerAddressMode::CLAMP_TO_EDGE,
        Wrap::Mirror => vk::SamplerAddressMode::MIRRORED_REPEAT,
    };
    let mip = if t.sampler.mip == Mip::Linear {
        vk::SamplerMipmapMode::LINEAR
    } else {
        vk::SamplerMipmapMode::NEAREST
    };
    let info = vk::SamplerCreateInfo::default()
        .mag_filter(filter(t.sampler.mag))
        .min_filter(filter(t.sampler.min))
        .mipmap_mode(mip)
        .address_mode_u(wrap(t.sampler.s))
        .address_mode_v(wrap(t.sampler.t))
        .address_mode_w(vk::SamplerAddressMode::CLAMP_TO_EDGE)
        .min_lod(0.)
        .max_lod((t.levels - 1) as f32)
        .max_anisotropy(1.);
    unsafe { device.raw.create_sampler(&info, None) }
        .map_err(|e| failure("create texture sampler", e))
}
