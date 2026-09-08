//! Record a fill and transfer-to-host memory dependency.
use super::Transfer;
use crate::gpu::{instance::failure, memory::Buffer};
use ash::vk;
impl Transfer<'_> {
    pub(super) fn record(&self, buffer: &Buffer<'_>, word: u32) -> Result<(), String> {
        let begin = vk::CommandBufferBeginInfo::default()
            .flags(vk::CommandBufferUsageFlags::ONE_TIME_SUBMIT);
        unsafe { self.device.raw.begin_command_buffer(self.command, &begin) }
            .map_err(|e| failure("begin command buffer", e))?;
        let barrier = vk::BufferMemoryBarrier::default()
            .buffer(buffer.raw)
            .offset(0)
            .size(buffer.size)
            .src_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
            .dst_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
            .src_access_mask(vk::AccessFlags::TRANSFER_WRITE)
            .dst_access_mask(vk::AccessFlags::HOST_READ);
        unsafe {
            self.device
                .raw
                .cmd_fill_buffer(self.command, buffer.raw, 0, buffer.size, word);
            self.device.raw.cmd_pipeline_barrier(
                self.command,
                vk::PipelineStageFlags::TRANSFER,
                vk::PipelineStageFlags::HOST,
                vk::DependencyFlags::empty(),
                &[],
                &[barrier],
                &[],
            );
            self.device.raw.end_command_buffer(self.command)
        }
        .map_err(|e| failure("record transfer", e))?;
        Ok(())
    }
}
