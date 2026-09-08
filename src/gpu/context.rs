//! Own the dynamically loaded Vulkan entry and instance for one operation.
use ash::{vk, Entry, Instance};

pub(super) struct Context {
    pub _entry: Entry,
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

impl Drop for Context {
    fn drop(&mut self) {
        // All logical devices borrowing this context have already been dropped.
        unsafe { self.instance.destroy_instance(None) };
    }
}
