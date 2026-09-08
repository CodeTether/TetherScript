//! Clear/store policies and attachment layouts.
use ash::vk;
pub(super) fn get() -> [vk::AttachmentDescription; 2] {
    let attachment = |format, final_layout, store| {
        vk::AttachmentDescription::default()
            .format(format)
            .samples(vk::SampleCountFlags::TYPE_1)
            .load_op(vk::AttachmentLoadOp::CLEAR)
            .store_op(store)
            .stencil_load_op(vk::AttachmentLoadOp::DONT_CARE)
            .stencil_store_op(vk::AttachmentStoreOp::DONT_CARE)
            .initial_layout(vk::ImageLayout::UNDEFINED)
            .final_layout(final_layout)
    };
    [
        attachment(
            vk::Format::R8G8B8A8_UNORM,
            vk::ImageLayout::TRANSFER_SRC_OPTIMAL,
            vk::AttachmentStoreOp::STORE,
        ),
        attachment(
            vk::Format::D32_SFLOAT,
            vk::ImageLayout::DEPTH_STENCIL_ATTACHMENT_OPTIMAL,
            vk::AttachmentStoreOp::DONT_CARE,
        ),
    ]
}
