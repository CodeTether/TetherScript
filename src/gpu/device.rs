//! A logical device owns its instance and is destroyed after operation resources.
use super::{context::Context, instance::failure};
use ash::vk;
mod compute;
mod create;
mod graphics;

pub(super) struct Device {
    pub context: Context,
    pub raw: ash::Device,
    pub queue: vk::Queue,
}

impl Device {
    pub(super) fn open(index: usize) -> Result<Self, String> {
        let context = Context::open(index)?;
        Self::create(context)
    }
}

impl Drop for Device {
    fn drop(&mut self) {
        // Synchronous operations ensure child buffers/commands are already retired.
        unsafe {
            let _ = self.raw.device_wait_idle();
            self.raw.destroy_device(None);
        }
    }
}
