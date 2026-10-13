//! No fallback when the GPU lacks float storage-image filtering support.
use super::*;
pub(super) fn check(device: &Device) -> Result<(), String> {
    let properties = unsafe {
        device
            .context
            .instance
            .get_physical_device_format_properties(
                device.context.physical,
                vk::Format::R32G32B32A32_SFLOAT,
            )
    };
    let needed = vk::FormatFeatureFlags::SAMPLED_IMAGE
        | vk::FormatFeatureFlags::STORAGE_IMAGE
        | vk::FormatFeatureFlags::SAMPLED_IMAGE_FILTER_LINEAR;
    if !properties.optimal_tiling_features.contains(needed) {
        return Err("gpu.render_gltf: RGBA32F environment storage/filtering unsupported".into());
    }
    Ok(())
}
