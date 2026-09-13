//! Record the actual GPU draw and color-image readback commands.
use super::{pipeline::Pipeline, targets::Targets};
use crate::gpu::{instance::failure, memory::Buffer, transfer::Transfer};
use ash::vk;
mod begin;
mod draws;
pub(super) fn record(
    t: &Transfer<'_>,
    target: &Targets<'_>,
    pipeline: &Pipeline<'_>,
    input: &Buffer<'_>,
    output: &Buffer<'_>,
    textures: &super::textures::Textures<'_>,
    model: &crate::gpu::gltf::Model,
) -> Result<(), String> {
    let begin =
        vk::CommandBufferBeginInfo::default().flags(vk::CommandBufferUsageFlags::ONE_TIME_SUBMIT);
    unsafe { t.device.raw.begin_command_buffer(t.command, &begin) }
        .map_err(|e| failure("begin render command", e))?;
    begin::pass(t, target);
    unsafe {
        t.device
            .raw
            .cmd_bind_pipeline(t.command, vk::PipelineBindPoint::GRAPHICS, pipeline.raw);
        t.device
            .raw
            .cmd_bind_vertex_buffers(t.command, 0, &[input.raw], &[0]);
        draws::record(t, pipeline, textures, model);
        t.device.raw.cmd_end_render_pass(t.command);
    }
    super::copy::record(t, target, output);
    unsafe { t.device.raw.end_command_buffer(t.command) }
        .map_err(|e| failure("end render command", e))
}
