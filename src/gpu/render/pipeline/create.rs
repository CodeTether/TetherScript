//! Compile fixed SPIR-V modules and link one graphics pipeline.
use super::*;
impl<'a> Pipeline<'a> {
    pub(in crate::gpu::render) fn new(
        device: &'a Device,
        pass: vk::RenderPass,
        width: u32,
        height: u32,
        texture_layout: vk::DescriptorSetLayout,
    ) -> Result<Self, String> {
        let mut pipeline = Self {
            device,
            raw: vk::Pipeline::null(),
            blended: vk::Pipeline::null(),
            layout: vk::PipelineLayout::null(),
            vertex: vk::ShaderModule::null(),
            fragment: vk::ShaderModule::null(),
        };
        pipeline.vertex = shader(device, include_bytes!("../shaders/preview.vert.spv"))?;
        pipeline.fragment = shader(device, include_bytes!("../shaders/preview.frag.spv"))?;
        let push = [vk::PushConstantRange::default()
            .stage_flags(vk::ShaderStageFlags::FRAGMENT)
            .size(super::super::material_push::SIZE)];
        let layouts = [texture_layout];
        pipeline.layout = unsafe {
            device.raw.create_pipeline_layout(
                &vk::PipelineLayoutCreateInfo::default()
                    .set_layouts(&layouts)
                    .push_constant_ranges(&push),
                None,
            )
        }
        .map_err(|e| failure("create pipeline layout", e))?;
        pipeline.raw =
            super::super::pipeline_create::create(&pipeline, pass, width, height, false)?;
        pipeline.blended =
            super::super::pipeline_create::create(&pipeline, pass, width, height, true)?;
        Ok(pipeline)
    }
}
fn shader(device: &Device, bytes: &[u8]) -> Result<vk::ShaderModule, String> {
    let words = bytes
        .chunks_exact(4)
        .map(|b| u32::from_le_bytes(b.try_into().unwrap()))
        .collect::<Vec<_>>();
    let info = vk::ShaderModuleCreateInfo::default().code(&words);
    unsafe { device.raw.create_shader_module(&info, None) }
        .map_err(|e| failure("create preview shader", e))
}
