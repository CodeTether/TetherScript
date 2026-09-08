//! Color/depth attachment layouts and dependencies for offscreen drawing.
use crate::gpu::{device::Device, instance::failure};
use ash::vk;
mod attachments;
mod dependencies;
pub(super) fn create(device: &Device) -> Result<vk::RenderPass, String> {
    let attachments = attachments::get();
    let colors = [vk::AttachmentReference::default()
        .attachment(0)
        .layout(vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL)];
    let depth = vk::AttachmentReference::default()
        .attachment(1)
        .layout(vk::ImageLayout::DEPTH_STENCIL_ATTACHMENT_OPTIMAL);
    let subpasses = [vk::SubpassDescription::default()
        .pipeline_bind_point(vk::PipelineBindPoint::GRAPHICS)
        .color_attachments(&colors)
        .depth_stencil_attachment(&depth)];
    let dependencies = dependencies::get();
    let info = vk::RenderPassCreateInfo::default()
        .attachments(&attachments)
        .subpasses(&subpasses)
        .dependencies(&dependencies);
    unsafe { device.raw.create_render_pass(&info, None) }
        .map_err(|e| failure("create render pass", e))
}
