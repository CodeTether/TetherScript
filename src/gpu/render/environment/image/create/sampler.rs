//! Linear/trilinear sampling with repeat longitude and clamped poles.
use super::*;
pub(super) fn create(device: &Device, levels: u32, repeat: bool) -> Result<vk::Sampler, String> {
    let info = vk::SamplerCreateInfo::default()
        .mag_filter(vk::Filter::LINEAR)
        .min_filter(vk::Filter::LINEAR)
        .mipmap_mode(vk::SamplerMipmapMode::LINEAR)
        .address_mode_u(if repeat {
            vk::SamplerAddressMode::REPEAT
        } else {
            vk::SamplerAddressMode::CLAMP_TO_EDGE
        })
        .address_mode_v(vk::SamplerAddressMode::CLAMP_TO_EDGE)
        .address_mode_w(vk::SamplerAddressMode::CLAMP_TO_EDGE)
        .max_lod((levels - 1) as f32)
        .max_anisotropy(1.);
    let sampler = unsafe { device.raw.create_sampler(&info, None) }
        .map_err(|e| failure("create environment sampler", e))?;
    Ok(sampler)
}
