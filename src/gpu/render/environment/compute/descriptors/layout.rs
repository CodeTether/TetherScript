//! Storage/sampler layout and bounded descriptor pool.
use super::*;
pub(super) fn create(k: &mut Kernel<'_>, count: u32) -> Result<(), String> {
    let types = [
        vk::DescriptorType::COMBINED_IMAGE_SAMPLER,
        vk::DescriptorType::STORAGE_IMAGE,
    ];
    let bindings = types
        .iter()
        .enumerate()
        .map(|(i, ty)| {
            vk::DescriptorSetLayoutBinding::default()
                .binding(i as u32)
                .descriptor_type(*ty)
                .descriptor_count(1)
                .stage_flags(vk::ShaderStageFlags::COMPUTE)
        })
        .collect::<Vec<_>>();
    let info = vk::DescriptorSetLayoutCreateInfo::default().bindings(&bindings);
    k.set_layout = unsafe { k.device.raw.create_descriptor_set_layout(&info, None) }
        .map_err(|e| failure("create environment compute descriptor layout", e))?;
    let sizes = types.map(|ty| vk::DescriptorPoolSize {
        ty,
        descriptor_count: count,
    });
    let info = vk::DescriptorPoolCreateInfo::default()
        .max_sets(count)
        .pool_sizes(&sizes);
    k.pool = unsafe { k.device.raw.create_descriptor_pool(&info, None) }
        .map_err(|e| failure("create environment compute pool", e))?;
    Ok(())
}
