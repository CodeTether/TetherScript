//! Owned Vulkan images and views, released before the logical device.
use crate::gpu::{device::Device, instance::failure};
use ash::vk;
pub(super) struct Image<'a> {
    pub device: &'a Device,
    pub raw: vk::Image,
    pub memory: vk::DeviceMemory,
    pub view: vk::ImageView,
}
mod create;
mod description;
mod view;
impl Drop for Image<'_> {
    fn drop(&mut self) {
        unsafe {
            if self.view != vk::ImageView::null() {
                self.device.raw.destroy_image_view(self.view, None);
            }
            self.device.raw.destroy_image(self.raw, None);
            if self.memory != vk::DeviceMemory::null() {
                self.device.raw.free_memory(self.memory, None);
            }
        }
    }
}
