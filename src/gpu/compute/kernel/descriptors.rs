//! Bind one bounded storage range containing both inputs and the output.
use super::*;
pub(super) fn create(k: &mut Kernel<'_>, buffer: &Buffer<'_>) -> Result<(), String> {
    let bindings = [vk::DescriptorSetLayoutBinding::default()
        .binding(0)
        .descriptor_type(vk::DescriptorType::STORAGE_BUFFER)
        .descriptor_count(1)
        .stage_flags(vk::ShaderStageFlags::COMPUTE)];
    let info = vk::DescriptorSetLayoutCreateInfo::default().bindings(&bindings);
    k.set_layout = unsafe { k.device.raw.create_descriptor_set_layout(&info, None) }
        .map_err(|e| failure("create vector-add descriptor layout", e))?;
    let sizes = [vk::DescriptorPoolSize::default()
        .ty(vk::DescriptorType::STORAGE_BUFFER)
        .descriptor_count(1)];
    let info = vk::DescriptorPoolCreateInfo::default()
        .max_sets(1)
        .pool_sizes(&sizes);
    k.pool = unsafe { k.device.raw.create_descriptor_pool(&info, None) }
        .map_err(|e| failure("create vector-add descriptor pool", e))?;
    let layouts = [k.set_layout];
    let info = vk::DescriptorSetAllocateInfo::default()
        .descriptor_pool(k.pool)
        .set_layouts(&layouts);
    k.set = unsafe { k.device.raw.allocate_descriptor_sets(&info) }
        .map_err(|e| failure("allocate vector-add descriptor set", e))?[0];
    let ranges = [vk::DescriptorBufferInfo::default()
        .buffer(buffer.raw)
        .range(buffer.size)];
    let writes = [vk::WriteDescriptorSet::default()
        .dst_set(k.set)
        .dst_binding(0)
        .descriptor_type(vk::DescriptorType::STORAGE_BUFFER)
        .buffer_info(&ranges)];
    unsafe { k.device.raw.update_descriptor_sets(&writes, &[]) };
    Ok(())
}
