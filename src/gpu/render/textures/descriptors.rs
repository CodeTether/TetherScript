//! One combined image/sampler descriptor per texture, including the white default.
use super::*;
use crate::gpu::gltf::material::Material;
mod environment;
mod write;
use crate::gpu::instance::failure;
pub(super) fn create(t: &mut Textures<'_>, materials: &[Material]) -> Result<(), String> {
    let bindings = (0..8)
        .map(|binding| {
            vk::DescriptorSetLayoutBinding::default()
                .binding(binding)
                .descriptor_type(vk::DescriptorType::COMBINED_IMAGE_SAMPLER)
                .descriptor_count(1)
                .stage_flags(vk::ShaderStageFlags::FRAGMENT)
        })
        .collect::<Vec<_>>();
    let layout = vk::DescriptorSetLayoutCreateInfo::default().bindings(&bindings);
    t.layout = unsafe { t.device.raw.create_descriptor_set_layout(&layout, None) }
        .map_err(|e| failure("create texture descriptor layout", e))?;
    let sizes = [vk::DescriptorPoolSize {
        ty: vk::DescriptorType::COMBINED_IMAGE_SAMPLER,
        descriptor_count: (materials.len() * 8) as u32,
    }];
    let pool = vk::DescriptorPoolCreateInfo::default()
        .max_sets(materials.len() as u32)
        .pool_sizes(&sizes);
    t.pool = unsafe { t.device.raw.create_descriptor_pool(&pool, None) }
        .map_err(|e| failure("create texture descriptor pool", e))?;
    let layouts = vec![t.layout; materials.len()];
    let allocate = vk::DescriptorSetAllocateInfo::default()
        .descriptor_pool(t.pool)
        .set_layouts(&layouts);
    t.sets = unsafe { t.device.raw.allocate_descriptor_sets(&allocate) }
        .map_err(|e| failure("allocate texture descriptors", e))?;
    write::materials(t, materials);
    environment::write(t);
    Ok(())
}
