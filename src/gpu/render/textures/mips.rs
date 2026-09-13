//! GPU SRGB-aware linear blits populate mip levels before fragment sampling.
use super::*;
mod blit;
pub(super) fn record(t: &Transfer<'_>, image: &Image<'_>, width: u32, height: u32) {
    let (mut w, mut h) = (width as i32, height as i32);
    for level in 1..image.levels {
        transitions::barrier(
            t,
            image,
            level - 1,
            1,
            vk::ImageLayout::TRANSFER_DST_OPTIMAL,
            vk::ImageLayout::TRANSFER_SRC_OPTIMAL,
        );
        let (nw, nh) = ((w / 2).max(1), (h / 2).max(1));
        blit::record(t, image, level, w, h, nw, nh);
        transitions::barrier(
            t,
            image,
            level - 1,
            1,
            vk::ImageLayout::TRANSFER_SRC_OPTIMAL,
            vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL,
        );
        w = nw;
        h = nh;
    }
    transitions::barrier(
        t,
        image,
        image.levels - 1,
        1,
        vk::ImageLayout::TRANSFER_DST_OPTIMAL,
        vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL,
    );
}
