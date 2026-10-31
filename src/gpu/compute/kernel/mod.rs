//! Own the fixed vector-add pipeline and descriptor resources for one call.
//! Construction installs null handles first so every partial failure is cleaned up.
use crate::gpu::{device::Device, instance::failure, memory::Buffer, transfer::Transfer};
use ash::vk;
mod descriptors;
mod drop;
mod pipeline;
mod record;

pub(super) struct Kernel<'a> {
    device: &'a Device,
    raw: vk::Pipeline,
    layout: vk::PipelineLayout,
    set_layout: vk::DescriptorSetLayout,
    pool: vk::DescriptorPool,
    module: vk::ShaderModule,
    set: vk::DescriptorSet,
}
impl<'a> Kernel<'a> {
    pub(super) fn new(device: &'a Device, buffer: &Buffer<'_>) -> Result<Self, String> {
        let mut kernel = Self {
            device,
            raw: vk::Pipeline::null(),
            layout: vk::PipelineLayout::null(),
            set_layout: vk::DescriptorSetLayout::null(),
            pool: vk::DescriptorPool::null(),
            module: vk::ShaderModule::null(),
            set: vk::DescriptorSet::null(),
        };
        descriptors::create(&mut kernel, buffer)?;
        pipeline::create(&mut kernel)?;
        Ok(kernel)
    }
    pub(super) fn record(&self, transfer: &Transfer<'_>, count: u32) -> Result<(), String> {
        record::run(self, transfer, count)
    }
}
