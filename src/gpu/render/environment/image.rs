//! Linear floating-point sampled/storage images own memory, full and per-mip views.
use super::*;
mod create;
mod views;
pub(in crate::gpu::render) struct Image<'a> {
    pub device: &'a Device,
    pub raw: vk::Image,
    pub memory: vk::DeviceMemory,
    pub view: vk::ImageView,
    pub sampler: vk::Sampler,
    pub mips: Vec<vk::ImageView>,
    pub levels: u32,
}
impl Drop for Image<'_> {
    fn drop(&mut self) {
        unsafe {
            if self.sampler != vk::Sampler::null() {
                self.device.raw.destroy_sampler(self.sampler, None);
            }
            for view in &self.mips {
                self.device.raw.destroy_image_view(*view, None);
            }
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
