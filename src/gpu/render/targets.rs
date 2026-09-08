//! Render targets own their images, render pass and framebuffer.
use super::image::Image;
use crate::gpu::{device::Device, instance::failure};
use ash::vk;
pub(super) struct Targets<'a> {
    pub device: &'a Device,
    pub color: Image<'a>,
    pub _depth: Image<'a>,
    pub pass: vk::RenderPass,
    pub frame: vk::Framebuffer,
    pub width: u32,
    pub height: u32,
}
impl<'a> Targets<'a> {
    pub(super) fn new(device: &'a Device, width: u32, height: u32) -> Result<Self, String> {
        let color = Image::new(device, width, height, false)?;
        let depth = Image::new(device, width, height, true)?;
        let pass = super::render_pass::create(device)?;
        let mut target = Self {
            device,
            color,
            _depth: depth,
            pass,
            frame: vk::Framebuffer::null(),
            width,
            height,
        };
        let views = [target.color.view, target._depth.view];
        let info = vk::FramebufferCreateInfo::default()
            .render_pass(pass)
            .attachments(&views)
            .width(width)
            .height(height)
            .layers(1);
        target.frame = unsafe { device.raw.create_framebuffer(&info, None) }
            .map_err(|e| failure("create framebuffer", e))?;
        Ok(target)
    }
}
impl Drop for Targets<'_> {
    fn drop(&mut self) {
        unsafe {
            if self.frame != vk::Framebuffer::null() {
                self.device.raw.destroy_framebuffer(self.frame, None);
            }
            self.device.raw.destroy_render_pass(self.pass, None);
        }
    }
}
