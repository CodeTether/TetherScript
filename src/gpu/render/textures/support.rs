//! Verify hardware support for SRGB sampling and linear mip blits.
use super::*;
use crate::gpu::gltf::textures::{Filter, Mip};
pub(super) fn supported(device: &Device, t: &Texture) -> Result<(), String> {
    let props = unsafe {
        device
            .context
            .instance
            .get_physical_device_format_properties(
                device.context.physical,
                vk::Format::R8G8B8A8_SRGB,
            )
    };
    let mut needed = vk::FormatFeatureFlags::SAMPLED_IMAGE;
    if t.levels > 1 {
        needed |= vk::FormatFeatureFlags::BLIT_SRC
            | vk::FormatFeatureFlags::BLIT_DST
            | vk::FormatFeatureFlags::SAMPLED_IMAGE_FILTER_LINEAR;
    }
    if t.sampler.mag == Filter::Linear
        || t.sampler.min == Filter::Linear
        || t.sampler.mip == Mip::Linear
    {
        needed |= vk::FormatFeatureFlags::SAMPLED_IMAGE_FILTER_LINEAR;
    }
    if !props.optimal_tiling_features.contains(needed) {
        return Err("gpu.render_gltf: SRGB texture sampling/blit format unsupported".into());
    }
    Ok(())
}
