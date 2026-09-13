//! Blit one mip level in linear-light SRGB space on the GPU.
use super::*;
pub(super) fn record(
    t: &Transfer<'_>,
    image: &Image<'_>,
    level: u32,
    w: i32,
    h: i32,
    nw: i32,
    nh: i32,
) {
    let layers = |level| {
        vk::ImageSubresourceLayers::default()
            .aspect_mask(vk::ImageAspectFlags::COLOR)
            .mip_level(level)
            .layer_count(1)
    };
    let blit = vk::ImageBlit::default()
        .src_subresource(layers(level - 1))
        .src_offsets([
            vk::Offset3D { x: 0, y: 0, z: 0 },
            vk::Offset3D { x: w, y: h, z: 1 },
        ])
        .dst_subresource(layers(level))
        .dst_offsets([
            vk::Offset3D { x: 0, y: 0, z: 0 },
            vk::Offset3D { x: nw, y: nh, z: 1 },
        ]);
    unsafe {
        t.device.raw.cmd_blit_image(
            t.command,
            image.raw,
            vk::ImageLayout::TRANSFER_SRC_OPTIMAL,
            image.raw,
            vk::ImageLayout::TRANSFER_DST_OPTIMAL,
            &[blit],
            vk::Filter::LINEAR,
        );
    }
}
