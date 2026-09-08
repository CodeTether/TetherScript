//! Record a device-side fill, synchronize host visibility, and wait for completion.
use super::Transfer;
use crate::gpu::{instance::failure, memory::Buffer};
use ash::vk;

impl Transfer<'_> {
    pub(in crate::gpu) fn fill(&mut self, buffer: &Buffer<'_>, word: u32) -> Result<(), String> {
        self.record(buffer, word)?;
        self.submit()
    }
    pub(in crate::gpu) fn submit(&mut self) -> Result<(), String> {
        let commands = [self.command];
        let submits = [vk::SubmitInfo::default().command_buffers(&commands)];
        unsafe {
            self.device
                .raw
                .queue_submit(self.device.queue, &submits, self.fence)
        }
        .map_err(|e| failure("submit transfer", e))?;
        self.submitted = true;
        unsafe {
            self.device
                .raw
                .wait_for_fences(&[self.fence], true, u64::MAX)
        }
        .map_err(|e| failure("wait for transfer fence", e))?;
        self.submitted = false;
        Ok(())
    }
}
