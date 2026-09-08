//! Copy the finished GPU color image into a coherent host-readable buffer.
use super::targets::Targets;
use crate::gpu::{memory::Buffer, transfer::Transfer};
use ash::vk;
pub(super) fn record(t: &Transfer<'_>, target: &Targets<'_>, output: &Buffer<'_>) {
    let layers = vk::ImageSubresourceLayers::default()
        .aspect_mask(vk::ImageAspectFlags::COLOR)
        .layer_count(1);
    let copy = vk::BufferImageCopy::default()
        .image_subresource(layers)
        .image_extent(vk::Extent3D {
            width: target.width,
            height: target.height,
            depth: 1,
        });
    let barrier = vk::BufferMemoryBarrier::default()
        .buffer(output.raw)
        .offset(0)
        .size(output.size)
        .src_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
        .dst_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
        .src_access_mask(vk::AccessFlags::TRANSFER_WRITE)
        .dst_access_mask(vk::AccessFlags::HOST_READ);
    unsafe {
        t.device.raw.cmd_copy_image_to_buffer(
            t.command,
            target.color.raw,
            vk::ImageLayout::TRANSFER_SRC_OPTIMAL,
            output.raw,
            &[copy],
        );
        t.device.raw.cmd_pipeline_barrier(
            t.command,
            vk::PipelineStageFlags::TRANSFER,
            vk::PipelineStageFlags::HOST,
            vk::DependencyFlags::empty(),
            &[],
            &[barrier],
            &[],
        );
    }
}
