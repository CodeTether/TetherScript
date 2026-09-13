//! One operation references the process-lifetime Vulkan loader/instance.
use ash::{vk, Instance};
use std::sync::Arc;

pub(super) struct Context {
    pub _shared: Arc<super::instance::shared::Shared>,
    pub instance: Instance,
    pub physical: vk::PhysicalDevice,
    pub properties: vk::PhysicalDeviceProperties,
    pub family: u32,
}

impl Context {
    pub(super) fn open(index: usize) -> Result<Self, String> {
        let mut context = super::instance::open()?;
        super::selection::select(&mut context, index)?;
        Ok(context)
    }
}
