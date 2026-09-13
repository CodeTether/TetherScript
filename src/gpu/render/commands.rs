//! Record the actual GPU draw and color-image readback commands.
use super::{pipeline::Pipeline, targets::Targets};
use crate::gpu::{instance::failure, memory::Buffer, transfer::Transfer};
use ash::vk;
mod begin;
pub(super) fn record(
    t: &Transfer<'_>,
    target: &Targets<'_>,
    pipeline: &Pipeline<'_>,
    input: &Buffer<'_>,
    output: &Buffer<'_>,
    batches: &[crate::gpu::gltf::Batch],
    textures: &super::textures::Textures<'_>,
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
        for batch in batches {
            t.device.raw.cmd_bind_descriptor_sets(
                t.command,
                vk::PipelineBindPoint::GRAPHICS,
                pipeline.layout,
                0,
                &[textures.sets[batch.texture]],
                &[],
            );
            t.device
                .raw
                .cmd_draw(t.command, batch.count, 1, batch.first, 0);
        }
        t.device.raw.cmd_end_render_pass(t.command);
    }
    super::copy::record(t, target, output);
    unsafe { t.device.raw.end_command_buffer(t.command) }
        .map_err(|e| failure("end render command", e))
}
