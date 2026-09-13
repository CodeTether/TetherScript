//! Explicit layouts/access dependencies for texture upload, mip blits and sampling.
use super::*;
mod access;
pub(super) fn barrier(
    t: &Transfer<'_>,
    image: &Image<'_>,
    base: u32,
    count: u32,
    old: vk::ImageLayout,
    new: vk::ImageLayout,
) {
    let (src_stage, src_access) = access::source(old);
    let (dst_stage, dst_access) = access::destination(new);
    let range = vk::ImageSubresourceRange::default()
        .aspect_mask(vk::ImageAspectFlags::COLOR)
        .base_mip_level(base)
        .level_count(count)
        .layer_count(1);
    let barrier = vk::ImageMemoryBarrier::default()
        .image(image.raw)
        .subresource_range(range)
        .old_layout(old)
        .new_layout(new)
        .src_access_mask(src_access)
        .dst_access_mask(dst_access)
        .src_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
        .dst_queue_family_index(vk::QUEUE_FAMILY_IGNORED);
    unsafe {
        t.device.raw.cmd_pipeline_barrier(
            t.command,
            src_stage,
            dst_stage,
            vk::DependencyFlags::empty(),
            &[],
            &[],
            &[barrier],
        );
    }
}
