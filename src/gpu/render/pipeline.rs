//! Pipeline/shader ownership, including cleanup after partial pipeline failure.
use crate::gpu::{device::Device, instance::failure};
use ash::vk;
pub(super) struct Pipeline<'a> {
    pub device: &'a Device,
    pub raw: vk::Pipeline,
    pub blended: vk::Pipeline,
    pub layout: vk::PipelineLayout,
    pub vertex: vk::ShaderModule,
    pub fragment: vk::ShaderModule,
}
mod create;
impl Drop for Pipeline<'_> {
    fn drop(&mut self) {
        unsafe {
            if self.blended != vk::Pipeline::null() {
                self.device.raw.destroy_pipeline(self.blended, None);
            }
            if self.raw != vk::Pipeline::null() {
                self.device.raw.destroy_pipeline(self.raw, None);
            }
            if self.layout != vk::PipelineLayout::null() {
                self.device.raw.destroy_pipeline_layout(self.layout, None);
            }
            if self.vertex != vk::ShaderModule::null() {
                self.device.raw.destroy_shader_module(self.vertex, None);
            }
            if self.fragment != vk::ShaderModule::null() {
                self.device.raw.destroy_shader_module(self.fragment, None);
            }
        }
    }
}
