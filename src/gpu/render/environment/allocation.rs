//! Charge actual driver allocations against the attenuated environment envelope.
use super::*;
pub(super) fn bind(image: &mut Image<'_>, remaining: &mut u64) -> Result<(), String> {
    let device = image.device;
    let requirements = unsafe { device.raw.get_image_memory_requirements(image.raw) };
    if requirements.size > *remaining {
        return Err("gpu.render_gltf: environment GPU allocation limit exceeded".into());
    }
    let properties = unsafe {
        device
            .context
            .instance
            .get_physical_device_memory_properties(device.context.physical)
    };
    let index = (0..properties.memory_type_count)
        .find(|i| {
            requirements.memory_type_bits & (1 << i) != 0
                && properties.memory_types[*i as usize]
                    .property_flags
                    .contains(vk::MemoryPropertyFlags::DEVICE_LOCAL)
        })
        .ok_or("gpu.render_gltf: no environment device memory")?;
    let info = vk::MemoryAllocateInfo::default()
        .allocation_size(requirements.size)
        .memory_type_index(index);
    image.memory = unsafe { device.raw.allocate_memory(&info, None) }
        .map_err(|e| failure("allocate environment memory", e))?;
    *remaining -= requirements.size;
    unsafe { device.raw.bind_image_memory(image.raw, image.memory, 0) }
        .map_err(|e| failure("bind environment memory", e))
}
