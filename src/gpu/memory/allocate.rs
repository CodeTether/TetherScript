//! Select compatible coherent host memory, allocate it, and bind the buffer.
use super::Buffer;
use crate::gpu::instance::failure;
use ash::vk;

pub(super) fn bind(buffer: &mut Buffer<'_>) -> Result<(), String> {
    let device = buffer.device;
    let requirements = unsafe { device.raw.get_buffer_memory_requirements(buffer.raw) };
    let properties = unsafe {
        device
            .context
            .instance
            .get_physical_device_memory_properties(device.context.physical)
    };
    let flags = vk::MemoryPropertyFlags::HOST_VISIBLE | vk::MemoryPropertyFlags::HOST_COHERENT;
    let index = (0..properties.memory_type_count)
        .find(|index| {
            requirements.memory_type_bits & (1 << index) != 0
                && properties.memory_types[*index as usize]
                    .property_flags
                    .contains(flags)
        })
        .ok_or_else(|| {
            "gpu: no compatible host-visible coherent memory for readback".to_string()
        })?;
    let info = vk::MemoryAllocateInfo::default()
        .allocation_size(requirements.size)
        .memory_type_index(index);
    buffer.memory = unsafe { device.raw.allocate_memory(&info, None) }
        .map_err(|e| failure("allocate buffer memory", e))?;
    unsafe { device.raw.bind_buffer_memory(buffer.raw, buffer.memory, 0) }
        .map_err(|e| failure("bind buffer memory", e))
}

// Buffer's Drop handles every failure after its raw buffer has been created.
