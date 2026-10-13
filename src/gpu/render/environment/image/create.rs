//! Explicit RGBA32F format support, image allocation and sampling parameters.
use super::*;
mod description;
mod sampler;
mod support;
impl<'a> Image<'a> {
    pub(in crate::gpu::render::environment) fn new(
        device: &'a Device,
        w: u32,
        h: u32,
        levels: u32,
        repeat: bool,
        budget: &mut u64,
    ) -> Result<Self, String> {
        support::check(device)?;
        let raw = unsafe {
            device
                .raw
                .create_image(&description::get(w, h, levels), None)
        }
        .map_err(|e| failure("create environment image", e))?;
        let mut image = Self {
            device,
            raw,
            memory: vk::DeviceMemory::null(),
            view: vk::ImageView::null(),
            sampler: vk::Sampler::null(),
            mips: vec![],
            levels,
        };
        allocation::bind(&mut image, budget)?;
        image.view = views::create(&image, 0, levels)?;
        for level in 0..levels {
            image.mips.push(views::create(&image, level, 1)?);
        }
        image.sampler = sampler::create(device, levels, repeat)?;
        Ok(image)
    }
}
