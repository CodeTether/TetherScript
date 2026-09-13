//! Format support and driver-reported allocation sizes are checked explicitly.
use super::*;
use crate::gpu::instance::failure;
pub(super) fn bind(image: &mut Image<'_>, budget: &mut u64) -> Result<(), String> {
    let device = image.device;
    let req = unsafe { device.raw.get_image_memory_requirements(image.raw) };
    if req.size > *budget {
        return Err("gpu.render_gltf: texture GPU allocations exceed 33 MiB".into());
    }
    let memory = unsafe {
        device
            .context
            .instance
            .get_physical_device_memory_properties(device.context.physical)
    };
    let index = (0..memory.memory_type_count)
        .find(|i| {
            req.memory_type_bits & (1 << i) != 0
                && memory.memory_types[*i as usize]
                    .property_flags
                    .contains(vk::MemoryPropertyFlags::DEVICE_LOCAL)
        })
        .ok_or("gpu.render_gltf: no texture device memory")?;
    let info = vk::MemoryAllocateInfo::default()
        .allocation_size(req.size)
        .memory_type_index(index);
    image.memory = unsafe { device.raw.allocate_memory(&info, None) }
        .map_err(|e| failure("allocate texture memory", e))?;
    *budget -= req.size;
    unsafe { device.raw.bind_image_memory(image.raw, image.memory, 0) }
        .map_err(|e| failure("bind texture memory", e))
}
