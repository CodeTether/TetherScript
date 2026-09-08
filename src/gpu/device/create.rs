//! Logical device creation after queue-family selection.
use super::*;
impl Device {
    pub(super) fn create(context: Context) -> Result<Self, String> {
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
