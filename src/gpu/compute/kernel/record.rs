//! Host upload, compute dispatch and shader-to-host readback dependency.
use super::*;
mod barrier;
pub(super) fn run(k: &Kernel<'_>, t: &Transfer<'_>, count: u32) -> Result<(), String> {
    let begin =
        vk::CommandBufferBeginInfo::default().flags(vk::CommandBufferUsageFlags::ONE_TIME_SUBMIT);
    unsafe { k.device.raw.begin_command_buffer(t.command, &begin) }
        .map_err(|e| failure("begin vector-add commands", e))?;
    barrier::record(k, t, true);
    unsafe {
        k.device
            .raw
            .cmd_bind_pipeline(t.command, vk::PipelineBindPoint::COMPUTE, k.raw);
        k.device.raw.cmd_bind_descriptor_sets(
            t.command,
            vk::PipelineBindPoint::COMPUTE,
            k.layout,
            0,
            &[k.set],
            &[],
        );
        k.device.raw.cmd_push_constants(
            t.command,
            k.layout,
            vk::ShaderStageFlags::COMPUTE,
            0,
            &count.to_ne_bytes(),
        );
        k.device
            .raw
            .cmd_dispatch(t.command, count.div_ceil(64), 1, 1);
    }
    barrier::record(k, t, false);
    unsafe { k.device.raw.end_command_buffer(t.command) }
        .map_err(|e| failure("end vector-add commands", e))
}
