//! Host writes to coherent upload buffers before queue submission.
use super::Buffer;
use crate::gpu::instance::failure;
use ash::vk;
impl Buffer<'_> {
    pub(in crate::gpu) fn write(&self, bytes: &[u8]) -> Result<(), String> {
        if bytes.len() as u64 != self.size {
            return Err("gpu: upload length differs from buffer size".into());
        }
        let pointer = unsafe {
            self.device
                .raw
                .map_memory(self.memory, 0, self.size, vk::MemoryMapFlags::empty())
        }
        .map_err(|e| failure("map vertex upload", e))?;
        // The allocation is host-visible/coherent; this operation owns the map.
        unsafe {
            std::ptr::copy_nonoverlapping(bytes.as_ptr(), pointer.cast::<u8>(), bytes.len());
            self.device.raw.unmap_memory(self.memory);
        }
        Ok(())
    }
}
