//! Create and clean up partial pipeline handles on Vulkan failure.
use super::*;
pub(super) fn create(
    p: &Pipeline<'_>,
    info: &vk::GraphicsPipelineCreateInfo<'_>,
) -> Result<vk::Pipeline, String> {
    match unsafe {
        p.device.raw.create_graphics_pipelines(
            vk::PipelineCache::null(),
            std::slice::from_ref(info),
            None,
        )
    } {
        Ok(pipelines) => Ok(pipelines[0]),
        Err((pipelines, e)) => {
            for pipeline in pipelines {
                unsafe {
                    p.device.raw.destroy_pipeline(pipeline, None);
                }
            }
            Err(failure("create graphics pipeline", e))
        }
    }
}
