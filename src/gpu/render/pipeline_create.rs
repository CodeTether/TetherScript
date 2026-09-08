//! Link the checked-in SPIR-V into a graphics pipeline for this render pass.
use super::{pipeline::Pipeline, pipeline_state as state};
use crate::gpu::instance::failure;
use ash::vk;
mod compile;
mod stages;
mod viewport;
pub(super) fn create(
    p: &Pipeline<'_>,
    pass: vk::RenderPass,
    width: u32,
    height: u32,
) -> Result<vk::Pipeline, String> {
    let stages = stages::get(p);
    let bindings = state::binding();
    let attributes = state::attributes();
    let vertex = vk::PipelineVertexInputStateCreateInfo::default()
        .vertex_binding_descriptions(&bindings)
        .vertex_attribute_descriptions(&attributes);
    let assembly = vk::PipelineInputAssemblyStateCreateInfo::default()
        .topology(vk::PrimitiveTopology::TRIANGLE_LIST);
    let (viewports, scissors) = viewport::arrays(width, height);
    let viewport = vk::PipelineViewportStateCreateInfo::default()
        .viewports(&viewports)
        .scissors(&scissors);
    let raster = state::raster();
    let depth = state::depth();
    let multisample = vk::PipelineMultisampleStateCreateInfo::default()
        .rasterization_samples(vk::SampleCountFlags::TYPE_1);
    let attachments = [vk::PipelineColorBlendAttachmentState::default()
        .color_write_mask(vk::ColorComponentFlags::RGBA)];
    let blend = vk::PipelineColorBlendStateCreateInfo::default().attachments(&attachments);
    let info = vk::GraphicsPipelineCreateInfo::default()
        .stages(&stages)
        .vertex_input_state(&vertex)
        .input_assembly_state(&assembly)
        .viewport_state(&viewport)
        .rasterization_state(&raster)
        .multisample_state(&multisample)
        .depth_stencil_state(&depth)
        .color_blend_state(&blend)
        .layout(p.layout)
        .render_pass(pass)
        .subpass(0);
    compile::create(p, &info)
}
