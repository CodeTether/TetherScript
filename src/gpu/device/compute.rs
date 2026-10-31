//! Select compute independently of graphics support for numeric workloads.
use super::*;
impl Device {
    pub(in crate::gpu) fn compute(index: usize) -> Result<Self, String> {
        let mut context = Context::open(index)?;
        let queues = unsafe {
            context
                .instance
                .get_physical_device_queue_family_properties(context.physical)
        };
        context.family = queues
            .iter()
            .position(|q| q.queue_count > 0 && q.queue_flags.contains(vk::QueueFlags::COMPUTE))
            .ok_or("gpu.vector_add: device has no compute queue")? as u32;
        Self::create(context)
    }
}
