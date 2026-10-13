//! Separate writable mip views and a full-chain sampled view.
use super::*;
pub(super) fn create(image: &Image<'_>, base: u32, count: u32) -> Result<vk::ImageView, String> {
    let range = vk::ImageSubresourceRange::default()
        .aspect_mask(vk::ImageAspectFlags::COLOR)
        .base_mip_level(base)
        .level_count(count)
        .layer_count(1);
    let info = vk::ImageViewCreateInfo::default()
        .image(image.raw)
        .view_type(vk::ImageViewType::TYPE_2D)
        .format(vk::Format::R32G32B32A32_SFLOAT)
        .subresource_range(range);
    unsafe { image.device.raw.create_image_view(&info, None) }
        .map_err(|e| failure("create environment image view", e))
}
