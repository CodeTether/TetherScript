//! Fixed shader stage entry points.
use super::*;
pub(super) fn get(p: &Pipeline<'_>) -> [vk::PipelineShaderStageCreateInfo<'static>; 2] {
    let entry = c"main";
    [
        vk::PipelineShaderStageCreateInfo::default()
            .stage(vk::ShaderStageFlags::VERTEX)
            .module(p.vertex)
            .name(entry),
        vk::PipelineShaderStageCreateInfo::default()
            .stage(vk::ShaderStageFlags::FRAGMENT)
            .module(p.fragment)
            .name(entry),
    ]
}
