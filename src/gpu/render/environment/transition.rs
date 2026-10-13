//! Explicit upload/compute/fragment dependencies; no implicit image-layout assumptions.
use super::*;
mod access;
pub(super) fn image(
    t: &Transfer<'_>,
    image: &Image<'_>,
    old: vk::ImageLayout,
    new: vk::ImageLayout,
) {
    let (src, read) = access::source(old);
    let (dst, write) = access::destination(new);
    let range = vk::ImageSubresourceRange::default()
        .aspect_mask(vk::ImageAspectFlags::COLOR)
        .level_count(image.levels)
        .layer_count(1);
    let barrier = vk::ImageMemoryBarrier::default()
        .image(image.raw)
        .subresource_range(range)
        .old_layout(old)
        .new_layout(new)
        .src_access_mask(read)
        .dst_access_mask(write)
        .src_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
        .dst_queue_family_index(vk::QUEUE_FAMILY_IGNORED);
    unsafe {
        t.device.raw.cmd_pipeline_barrier(
            t.command,
            src,
            dst,
            vk::DependencyFlags::empty(),
            &[],
            &[],
            &[barrier],
        );
    }
}
