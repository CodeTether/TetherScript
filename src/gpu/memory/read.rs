//! Coherent readback after fence completion.
use super::Buffer;
use crate::gpu::instance::failure;
use ash::vk;
impl Buffer<'_> {
    pub(in crate::gpu) fn read(&self) -> Result<Vec<u8>, String> {
        let pointer = unsafe {
            self.device
                .raw
                .map_memory(self.memory, 0, self.size, vk::MemoryMapFlags::empty())
        }
        .map_err(|e| failure("map readback buffer", e))?;
        // Fence completion and a transfer-to-host barrier precede this coherent read.
        let bytes = unsafe { std::slice::from_raw_parts(pointer.cast::<u8>(), self.size as usize) }
            .to_vec();
        unsafe { self.device.raw.unmap_memory(self.memory) };
        Ok(bytes)
    }
}
