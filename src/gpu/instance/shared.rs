//! Keep one lazy process-wide loader/instance rather than churn driver libraries.
//! This does not grant authority; callers reach this only after a GPU grant.
use super::failure;
use ash::{vk, Entry, Instance};
use std::sync::{Arc, OnceLock};
pub(in crate::gpu) struct Shared {
    pub raw: Instance,
    _entry: Entry,
}
static SHARED: OnceLock<Result<Arc<Shared>, String>> = OnceLock::new();

pub(super) fn get() -> Result<Arc<Shared>, String> {
    SHARED
        .get_or_init(|| {
            let entry = unsafe { Entry::load() }.map_err(|e| format!("gpu: load Vulkan: {e}"))?;
            let application = vk::ApplicationInfo::default().api_version(vk::API_VERSION_1_0);
            let info = vk::InstanceCreateInfo::default().application_info(&application);
            let raw = unsafe { entry.create_instance(&info, None) }
                .map_err(|e| failure("create instance", e))?;
            Ok(Arc::new(Shared { raw, _entry: entry }))
        })
        .clone()
}

impl Drop for Shared {
    fn drop(&mut self) {
        unsafe {
            self.raw.destroy_instance(None);
        }
    }
}

// The static Arc retains the instance until process exit. Logical devices and
// their buffers/images remain operation-scoped and are explicitly destroyed.
