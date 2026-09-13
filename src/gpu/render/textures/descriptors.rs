//! One combined image/sampler descriptor per texture, including the white default.
use super::*;
use crate::gpu::instance::failure;
pub(super) fn create(t: &mut Textures<'_>) -> Result<(), String> {
    let bindings = [vk::DescriptorSetLayoutBinding::default()
        .binding(0)
        .descriptor_type(vk::DescriptorType::COMBINED_IMAGE_SAMPLER)
        .descriptor_count(1)
        .stage_flags(vk::ShaderStageFlags::FRAGMENT)];
    let layout = vk::DescriptorSetLayoutCreateInfo::default().bindings(&bindings);
    t.layout = unsafe { t.device.raw.create_descriptor_set_layout(&layout, None) }
        .map_err(|e| failure("create texture descriptor layout", e))?;
    let sizes = [vk::DescriptorPoolSize {
        ty: vk::DescriptorType::COMBINED_IMAGE_SAMPLER,
        descriptor_count: t.images.len() as u32,
    }];
    let pool = vk::DescriptorPoolCreateInfo::default()
        .max_sets(t.images.len() as u32)
        .pool_sizes(&sizes);
    t.pool = unsafe { t.device.raw.create_descriptor_pool(&pool, None) }
        .map_err(|e| failure("create texture descriptor pool", e))?;
    let layouts = vec![t.layout; t.images.len()];
    let allocate = vk::DescriptorSetAllocateInfo::default()
        .descriptor_pool(t.pool)
        .set_layouts(&layouts);
    t.sets = unsafe { t.device.raw.allocate_descriptor_sets(&allocate) }
        .map_err(|e| failure("allocate texture descriptors", e))?;
    for (set, image) in t.sets.iter().zip(&t.images) {
        let info = [vk::DescriptorImageInfo::default()
            .sampler(image.sampler)
            .image_view(image.view)
            .image_layout(vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL)];
        let write = [vk::WriteDescriptorSet::default()
            .dst_set(*set)
            .dst_binding(0)
            .descriptor_type(vk::DescriptorType::COMBINED_IMAGE_SAMPLER)
            .image_info(&info)];
        unsafe {
            t.device.raw.update_descriptor_sets(&write, &[]);
        }
    }
    Ok(())
}
