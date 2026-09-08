//! A logical device owns its instance and is destroyed after operation resources.
use super::{context::Context, instance::failure};
use ash::vk;

pub(super) struct Device {
    pub context: Context,
    pub raw: ash::Device,
    pub queue: vk::Queue,
}

impl Device {
    pub(super) fn open(index: usize) -> Result<Self, String> {
        let context = Context::open(index)?;
        let priorities = [1.0];
        let queues = [vk::DeviceQueueCreateInfo::default()
            .queue_family_index(context.family)
            .queue_priorities(&priorities)];
        let create = vk::DeviceCreateInfo::default().queue_create_infos(&queues);
        let raw = unsafe {
            context
                .instance
                .create_device(context.physical, &create, None)
        }
        .map_err(|e| failure("create logical device", e))?;
        let queue = unsafe { raw.get_device_queue(context.family, 0) };
        Ok(Self {
            context,
            raw,
            queue,
        })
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
