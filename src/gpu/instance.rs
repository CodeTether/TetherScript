//! Vulkan instance creation and hardware-only adapter selection.
use super::context::Context;
use ash::{vk, Entry};

pub(super) fn open() -> Result<Context, String> {
    // Load the platform Vulkan loader; keep Entry alive through instance teardown.
    let entry = unsafe { Entry::load() }.map_err(|e| format!("gpu: load Vulkan: {e}"))?;
    let application = vk::ApplicationInfo::default().api_version(vk::API_VERSION_1_0);
    let info = vk::InstanceCreateInfo::default().application_info(&application);
    let instance =
        unsafe { entry.create_instance(&info, None) }.map_err(|e| failure("create instance", e))?;
    Ok(Context {
        _entry: entry,
        instance,
        physical: vk::PhysicalDevice::null(),
        properties: Default::default(),
        family: 0,
    })
}

pub(super) fn failure(operation: &str, error: vk::Result) -> String {
    format!("gpu: {operation}: Vulkan status {}", error.as_raw())
}
