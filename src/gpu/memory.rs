//! Host-visible coherent transfer buffers, with explicit Vulkan ownership.
use super::{device::Device, instance::failure};
use ash::vk;
mod allocate;
mod read;

pub(super) struct Buffer<'a> {
    pub device: &'a Device,
    pub raw: vk::Buffer,
    pub memory: vk::DeviceMemory,
    pub size: vk::DeviceSize,
}

impl<'a> Buffer<'a> {
    pub(super) fn new(device: &'a Device, size: usize) -> Result<Self, String> {
        let info = vk::BufferCreateInfo::default()
            .size(size as u64)
            .usage(vk::BufferUsageFlags::TRANSFER_DST)
            .sharing_mode(vk::SharingMode::EXCLUSIVE);
        let raw = unsafe { device.raw.create_buffer(&info, None) }
            .map_err(|e| failure("create buffer", e))?;
        let mut buffer = Self {
            device,
            raw,
            memory: vk::DeviceMemory::null(),
            size: size as u64,
        };
        allocate::bind(&mut buffer)?;
        Ok(buffer)
    }
}

impl Drop for Buffer<'_> {
    fn drop(&mut self) {
        unsafe {
            self.device.raw.destroy_buffer(self.raw, None);
            if self.memory != vk::DeviceMemory::null() {
                self.device.raw.free_memory(self.memory, None);
            }
        }
    }
}
