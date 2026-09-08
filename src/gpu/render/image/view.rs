//! Image view construction for color and depth aspects.
use super::*;
pub(super) fn create(
    image: &Image<'_>,
    format: vk::Format,
    depth: bool,
) -> Result<vk::ImageView, String> {
    let device = image.device;
    let raw = image.raw;
    let aspect = if depth {
        vk::ImageAspectFlags::DEPTH
    } else {
        vk::ImageAspectFlags::COLOR
    };
    let range = vk::ImageSubresourceRange::default()
        .aspect_mask(aspect)
        .level_count(1)
        .layer_count(1);
    let info = vk::ImageViewCreateInfo::default()
        .image(raw)
        .view_type(vk::ImageViewType::TYPE_2D)
        .format(format)
        .subresource_range(range);
    let view = unsafe { device.raw.create_image_view(&info, None) }
        .map_err(|e| failure("create render image view", e))?;
    Ok(view)
}
