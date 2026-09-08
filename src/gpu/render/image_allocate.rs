//! Device-local image allocation with complete failure cleanup in Image::drop.
use super::image::Image;
use crate::gpu::instance::failure;
use ash::vk;
pub(super) fn bind(image: &mut Image<'_>) -> Result<(), String> {
    let device = image.device;
    let req = unsafe { device.raw.get_image_memory_requirements(image.raw) };
    if req.size > 64 * 1024 * 1024 {
        return Err("gpu.render_gltf: driver image allocation exceeds 64 MiB".into());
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
        .ok_or("gpu.render_gltf: no device-local image memory")?;
    let info = vk::MemoryAllocateInfo::default()
        .allocation_size(req.size)
        .memory_type_index(index);
    image.memory = unsafe { device.raw.allocate_memory(&info, None) }
        .map_err(|e| failure("allocate image memory", e))?;
    unsafe { device.raw.bind_image_memory(image.raw, image.memory, 0) }
        .map_err(|e| failure("bind image memory", e))
}
