//! Upload decoded linear HDR texels; compute performs the actual environment filtering.
use super::*;
pub(super) fn record(
    t: &Transfer<'_>,
    image: &Image<'_>,
    source: &data::Environment,
    staging: &Buffer<'_>,
) {
    transition::image(
        t,
        image,
        vk::ImageLayout::UNDEFINED,
        vk::ImageLayout::TRANSFER_DST_OPTIMAL,
    );
    let layers = vk::ImageSubresourceLayers::default()
        .aspect_mask(vk::ImageAspectFlags::COLOR)
        .layer_count(1);
    let region = vk::BufferImageCopy::default()
        .image_subresource(layers)
        .image_extent(vk::Extent3D {
            width: source.width,
            height: source.height,
            depth: 1,
        });
    unsafe {
        t.device.raw.cmd_copy_buffer_to_image(
            t.command,
            staging.raw,
            image.raw,
            vk::ImageLayout::TRANSFER_DST_OPTIMAL,
            &[region],
        );
    }
    transition::image(
        t,
        image,
        vk::ImageLayout::TRANSFER_DST_OPTIMAL,
        vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL,
    );
}
