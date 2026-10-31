//! Explicit coherent host/storage dependencies around the single dispatch.
use super::*;
pub(super) fn record(k: &Kernel<'_>, t: &Transfer<'_>, upload: bool) {
    let (src, dst, read, write) = if upload {
        (
            vk::PipelineStageFlags::HOST,
            vk::PipelineStageFlags::COMPUTE_SHADER,
            vk::AccessFlags::HOST_WRITE,
            vk::AccessFlags::SHADER_READ | vk::AccessFlags::SHADER_WRITE,
        )
    } else {
        (
            vk::PipelineStageFlags::COMPUTE_SHADER,
            vk::PipelineStageFlags::HOST,
            vk::AccessFlags::SHADER_WRITE,
            vk::AccessFlags::HOST_READ,
        )
    };
    let barriers = [vk::MemoryBarrier::default()
        .src_access_mask(read)
        .dst_access_mask(write)];
    unsafe {
        k.device.raw.cmd_pipeline_barrier(
            t.command,
            src,
            dst,
            vk::DependencyFlags::empty(),
            &barriers,
            &[],
            &[],
        );
    }
}
