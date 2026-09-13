//! Allocate a GPU image before constructing its view.
use super::*;
impl<'a> Image<'a> {
    pub(in crate::gpu::render) fn new(
        device: &'a Device,
        width: u32,
        height: u32,
        depth: bool,
    ) -> Result<Self, String> {
        let format = if depth {
            vk::Format::D32_SFLOAT
        } else {
            vk::Format::R8G8B8A8_SRGB
        };
        let properties = unsafe {
            device
                .context
                .instance
                .get_physical_device_format_properties(device.context.physical, format)
        };
        let needed = if depth {
            vk::FormatFeatureFlags::DEPTH_STENCIL_ATTACHMENT
        } else {
            vk::FormatFeatureFlags::COLOR_ATTACHMENT
                | vk::FormatFeatureFlags::COLOR_ATTACHMENT_BLEND
        };
        if !properties.optimal_tiling_features.contains(needed) {
            return Err("gpu.render_gltf: render attachment format is unsupported".into());
        }
        let info = description::get(format, width, height, depth);
        let raw = unsafe { device.raw.create_image(&info, None) }
            .map_err(|e| failure("create render image", e))?;
        let mut image = Self {
            device,
            raw,
            memory: vk::DeviceMemory::null(),
            view: vk::ImageView::null(),
        };
        super::super::image_allocate::bind(&mut image)?;
        image.view = view::create(&image, format, depth)?;
        Ok(image)
    }
}
