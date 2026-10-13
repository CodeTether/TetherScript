//! GPU texture resources stay alive through fence completion and descriptor use.
mod allocation;
mod create;
mod descriptors;
mod format;
mod image;
mod mips;
mod sampler;
mod support;
mod transitions;
mod upload;
use crate::gpu::{device::Device, gltf::textures::Texture, memory::Buffer, transfer::Transfer};
use ash::vk;
use image::Image;
pub(super) struct Textures<'a> {
    pub device: &'a Device,
    images: Vec<Image<'a>>,
    environment: Option<super::environment::Environment<'a>>,
    pub pool: vk::DescriptorPool,
    pub layout: vk::DescriptorSetLayout,
    pub sets: Vec<vk::DescriptorSet>,
}
impl<'a> Textures<'a> {
    pub(super) fn new(
        device: &'a Device,
        textures: &[Texture],
        materials: &[crate::gpu::gltf::material::Material],
        environment: Option<&crate::gpu::gltf::environment::Environment>,
    ) -> Result<Self, String> {
        create::new(device, textures, materials, environment)
    }
}
impl Drop for Textures<'_> {
    fn drop(&mut self) {
        unsafe {
            if self.pool != vk::DescriptorPool::null() {
                self.device.raw.destroy_descriptor_pool(self.pool, None);
            }
            if self.layout != vk::DescriptorSetLayout::null() {
                self.device
                    .raw
                    .destroy_descriptor_set_layout(self.layout, None);
            }
        }
    }
}
