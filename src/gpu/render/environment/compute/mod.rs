//! Compute pipeline, descriptor ownership and bounded output dispatches.
use super::*;
mod create;
mod descriptors;
mod pipeline;
mod record;
pub(super) struct Kernel<'a> {
    device: &'a Device,
    raw: vk::Pipeline,
    layout: vk::PipelineLayout,
    set_layout: vk::DescriptorSetLayout,
    pool: vk::DescriptorPool,
    module: vk::ShaderModule,
    sets: Vec<vk::DescriptorSet>,
}
impl<'a> Kernel<'a> {
    pub(super) fn new(
        device: &'a Device,
        source: &Image<'_>,
        diffuse: &Image<'_>,
        specular: &Image<'_>,
        lut: &Image<'_>,
    ) -> Result<Self, String> {
        create::new(device, source, diffuse, specular, lut)
    }
    pub(super) fn record(&self, t: &Transfer<'_>) {
        record::dispatch(self, t)
    }
}
mod drop;
