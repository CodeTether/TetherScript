//! Rendering requires a graphics-capable family, not merely a transfer queue.
use super::*;
impl Device {
    pub(in crate::gpu) fn graphics(index: usize, compute: bool) -> Result<Self, String> {
        let mut context = Context::open(index)?;
        let queues = unsafe {
            context
                .instance
                .get_physical_device_queue_family_properties(context.physical)
        };
        context.family = queues
            .iter()
            .position(|q| {
                q.queue_count > 0
                    && q.queue_flags.contains(if compute {
                        vk::QueueFlags::GRAPHICS | vk::QueueFlags::COMPUTE
                    } else {
                        vk::QueueFlags::GRAPHICS
                    })
            })
            .ok_or("gpu.render_gltf: device has no graphics queue")?
            as u32;
        Self::create(context)
    }
}
