//! Select a real adapter and a transfer-capable queue family.
use super::{context::Context, instance::failure};
use ash::vk;
pub(super) fn select(context: &mut Context, index: usize) -> Result<(), String> {
    let devices = unsafe { context.instance.enumerate_physical_devices() }
        .map_err(|e| failure("enumerate devices", e))?;
    let hardware = devices
        .into_iter()
        .filter_map(|physical| {
            let properties = unsafe { context.instance.get_physical_device_properties(physical) };
            super::hardware::eligible(properties.device_type).then_some((physical, properties))
        })
        .collect::<Vec<_>>();
    let (physical, properties) = hardware.get(index).copied().ok_or_else(|| {
        format!(
            "gpu: hardware device {index} unavailable ({} hardware devices; no software fallback)",
            hardware.len()
        )
    })?;
    let families = unsafe {
        context
            .instance
            .get_physical_device_queue_family_properties(physical)
    };
    let family = families
        .iter()
        .position(|family| {
            family.queue_count > 0
                && family.queue_flags.intersects(
                    vk::QueueFlags::TRANSFER | vk::QueueFlags::GRAPHICS | vk::QueueFlags::COMPUTE,
                )
        })
        .ok_or_else(|| format!("gpu: device {index} has no transfer-capable queue"))?;
    context.physical = physical;
    context.properties = properties;
    context.family = family as u32;
    Ok(())
}
