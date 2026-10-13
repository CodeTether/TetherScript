//! Descriptor update borrows remain valid until Vulkan copies their contents.
use super::*;
pub(super) fn set(
    device: &Device,
    set: vk::DescriptorSet,
    source: &Image<'_>,
    view: vk::ImageView,
) {
    let input = [vk::DescriptorImageInfo::default()
        .sampler(source.sampler)
        .image_view(source.view)
        .image_layout(vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL)];
    let output = [vk::DescriptorImageInfo::default()
        .image_view(view)
        .image_layout(vk::ImageLayout::GENERAL)];
    let writes = [
        vk::WriteDescriptorSet::default()
            .dst_set(set)
            .dst_binding(0)
            .descriptor_type(vk::DescriptorType::COMBINED_IMAGE_SAMPLER)
            .image_info(&input),
        vk::WriteDescriptorSet::default()
            .dst_set(set)
            .dst_binding(1)
            .descriptor_type(vk::DescriptorType::STORAGE_IMAGE)
            .image_info(&output),
    ];
    unsafe {
        device.raw.update_descriptor_sets(&writes, &[]);
    }
}
