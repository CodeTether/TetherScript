//! Allocate one sampled image and create all owned handles.
use super::*;
impl<'a> Image<'a> {
    pub(in crate::gpu::render::textures) fn new(
        device: &'a Device,
        texture: &Texture,
        budget: &mut u64,
    ) -> Result<Self, String> {
        support::supported(device, texture)?;
        let info = description::get(texture);
        let raw = unsafe { device.raw.create_image(&info, None) }
            .map_err(|e| failure("create texture image", e))?;
        let mut image = Self {
            device,
            raw,
            memory: vk::DeviceMemory::null(),
            view: vk::ImageView::null(),
            sampler: vk::Sampler::null(),
            levels: texture.levels,
        };
        allocation::bind(&mut image, budget)?;
        let range = vk::ImageSubresourceRange::default()
            .aspect_mask(vk::ImageAspectFlags::COLOR)
            .level_count(texture.levels)
            .layer_count(1);
        let view = vk::ImageViewCreateInfo::default()
            .image(raw)
            .view_type(vk::ImageViewType::TYPE_2D)
            .format(vk::Format::R8G8B8A8_SRGB)
            .subresource_range(range);
        image.view = unsafe { device.raw.create_image_view(&view, None) }
            .map_err(|e| failure("create texture view", e))?;
        image.sampler = sampler::create(device, texture)?;
        Ok(image)
    }
}
