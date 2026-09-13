//! Access the lazy shared Vulkan instance for hardware-only adapter selection.
use super::context::Context;
use ash::vk;
pub(super) mod shared;

pub(super) fn open() -> Result<Context, String> {
    let shared = shared::get()?;
    let instance = shared.raw.clone();
    Ok(Context {
        _shared: shared,
        instance,
        physical: vk::PhysicalDevice::null(),
        properties: Default::default(),
        family: 0,
    })
}

pub(super) fn failure(operation: &str, error: vk::Result) -> String {
    format!("gpu: {operation}: Vulkan status {}", error.as_raw())
}
