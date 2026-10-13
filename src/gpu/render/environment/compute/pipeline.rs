//! Compile the fixed compute SPIR-V without accepting user shader code.
use super::*;
pub(super) fn create(k: &mut Kernel<'_>) -> Result<(), String> {
    let code = include_bytes!("../../shaders/environment.comp.spv")
        .chunks_exact(4)
        .map(|b| u32::from_le_bytes(b.try_into().unwrap()))
        .collect::<Vec<_>>();
    let info = vk::ShaderModuleCreateInfo::default().code(&code);
    k.module = unsafe { k.device.raw.create_shader_module(&info, None) }
        .map_err(|e| failure("create environment compute shader", e))?;
    let sets = [k.set_layout];
    let push = [vk::PushConstantRange::default()
        .stage_flags(vk::ShaderStageFlags::COMPUTE)
        .size(16)];
    let info = vk::PipelineLayoutCreateInfo::default()
        .set_layouts(&sets)
        .push_constant_ranges(&push);
    k.layout = unsafe { k.device.raw.create_pipeline_layout(&info, None) }
        .map_err(|e| failure("create environment compute layout", e))?;
    let stage = vk::PipelineShaderStageCreateInfo::default()
        .stage(vk::ShaderStageFlags::COMPUTE)
        .module(k.module)
        .name(c"main");
    let info = vk::ComputePipelineCreateInfo::default()
        .stage(stage)
        .layout(k.layout);
    match unsafe {
        k.device
            .raw
            .create_compute_pipelines(vk::PipelineCache::null(), &[info], None)
    } {
        Ok(pipelines) => {
            k.raw = pipelines[0];
            Ok(())
        }
        Err((partial, error)) => {
            for pipeline in partial {
                unsafe {
                    k.device.raw.destroy_pipeline(pipeline, None);
                }
            }
            Err(failure("create environment compute pipeline", error))
        }
    }
}
