//! Initialize handles before any fallible Vulkan operation for safe partial cleanup.
use super::*;
pub(super) fn new<'a>(
    device: &'a Device,
    source: &Image<'_>,
    diffuse: &Image<'_>,
    specular: &Image<'_>,
    lut: &Image<'_>,
) -> Result<Kernel<'a>, String> {
    let mut kernel = Kernel {
        device,
        raw: vk::Pipeline::null(),
        layout: vk::PipelineLayout::null(),
        set_layout: vk::DescriptorSetLayout::null(),
        pool: vk::DescriptorPool::null(),
        module: vk::ShaderModule::null(),
        sets: vec![],
    };
    descriptors::create(&mut kernel, source, diffuse, specular, lut)?;
    pipeline::create(&mut kernel)?;
    Ok(kernel)
}
