//! Write all five fixed material bindings; absent channels use the white image.
use super::*;
pub(super) fn materials(t: &Textures<'_>, materials: &[Material]) {
    for (set, material) in t.sets.iter().zip(materials) {
        for (binding, slot) in material.textures.iter().enumerate() {
            let image = &t.images[slot.unwrap_or(0)];
            let info = [vk::DescriptorImageInfo::default()
                .sampler(image.sampler)
                .image_view(image.view)
                .image_layout(vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL)];
            let writes = [vk::WriteDescriptorSet::default()
                .dst_set(*set)
                .dst_binding(binding as u32)
                .descriptor_type(vk::DescriptorType::COMBINED_IMAGE_SAMPLER)
                .image_info(&info)];
            unsafe {
                t.device.raw.update_descriptor_sets(&writes, &[]);
            }
        }
    }
}
