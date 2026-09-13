//! Access masks for the three texture lifecycle layouts.
use ash::vk;
pub(super) fn source(layout: vk::ImageLayout) -> (vk::PipelineStageFlags, vk::AccessFlags) {
    if layout == vk::ImageLayout::UNDEFINED {
        (
            vk::PipelineStageFlags::TOP_OF_PIPE,
            vk::AccessFlags::empty(),
        )
    } else {
        (
            vk::PipelineStageFlags::TRANSFER,
            vk::AccessFlags::TRANSFER_WRITE | vk::AccessFlags::TRANSFER_READ,
        )
    }
}
pub(super) fn destination(layout: vk::ImageLayout) -> (vk::PipelineStageFlags, vk::AccessFlags) {
    if layout == vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL {
        (
            vk::PipelineStageFlags::FRAGMENT_SHADER,
            vk::AccessFlags::SHADER_READ,
        )
    } else {
        (
            vk::PipelineStageFlags::TRANSFER,
            vk::AccessFlags::TRANSFER_WRITE | vk::AccessFlags::TRANSFER_READ,
        )
    }
}
