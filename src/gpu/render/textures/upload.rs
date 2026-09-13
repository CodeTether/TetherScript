//! One bounded coherent staging buffer uploads the base image; GPU builds mips.
use super::*;
use crate::gpu::instance::failure;
pub(super) fn texture(device: &Device, image: &Image<'_>, texture: &Texture) -> Result<(), String> {
    let staging = Buffer::with_usage(
        device,
        texture.pixels.len(),
        vk::BufferUsageFlags::TRANSFER_SRC,
    )?;
    staging.write(&texture.pixels)?;
    let mut transfer = Transfer::new(device)?;
    let begin =
        vk::CommandBufferBeginInfo::default().flags(vk::CommandBufferUsageFlags::ONE_TIME_SUBMIT);
    unsafe { device.raw.begin_command_buffer(transfer.command, &begin) }
        .map_err(|e| failure("begin texture upload", e))?;
    transitions::barrier(
        &transfer,
        image,
        0,
        image.levels,
        vk::ImageLayout::UNDEFINED,
        vk::ImageLayout::TRANSFER_DST_OPTIMAL,
    );
    let layers = vk::ImageSubresourceLayers::default()
        .aspect_mask(vk::ImageAspectFlags::COLOR)
        .layer_count(1);
    let copy = vk::BufferImageCopy::default()
        .image_subresource(layers)
        .image_extent(vk::Extent3D {
            width: texture.width,
            height: texture.height,
            depth: 1,
        });
    unsafe {
        device.raw.cmd_copy_buffer_to_image(
            transfer.command,
            staging.raw,
            image.raw,
            vk::ImageLayout::TRANSFER_DST_OPTIMAL,
            &[copy],
        );
    }
    mips::record(&transfer, image, texture.width, texture.height);
    unsafe { device.raw.end_command_buffer(transfer.command) }
        .map_err(|e| failure("end texture upload", e))?;
    transfer.submit()
}
