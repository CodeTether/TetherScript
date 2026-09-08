//! Command-pool and fence lifetimes for one synchronous GPU transfer.
use super::device::Device;
use ash::vk;
mod create;
mod record;
mod submit;

pub(super) struct Transfer<'a> {
    pub device: &'a Device,
    pub pool: vk::CommandPool,
    pub fence: vk::Fence,
    pub command: vk::CommandBuffer,
    pub submitted: bool,
}

impl<'a> Transfer<'a> {
    pub(super) fn new(device: &'a Device) -> Result<Self, String> {
        create::new(device)
    }
}

impl Drop for Transfer<'_> {
    fn drop(&mut self) {
        unsafe {
            // On an execution error, retire submitted work before freeing resources.
            if self.submitted {
                let _ = self.device.raw.device_wait_idle();
            }
            if self.fence != vk::Fence::null() {
                self.device.raw.destroy_fence(self.fence, None);
            }
            self.device.raw.destroy_command_pool(self.pool, None);
        }
    }
}
