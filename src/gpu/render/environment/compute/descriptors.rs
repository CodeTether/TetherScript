//! One storage view per output dispatch, sharing the sampled HDR source.
use super::*;
mod layout;
mod write;
pub(super) fn create(
    k: &mut Kernel<'_>,
    source: &Image<'_>,
    diffuse: &Image<'_>,
    specular: &Image<'_>,
    lut: &Image<'_>,
) -> Result<(), String> {
    let count = specular.levels + 2;
    layout::create(k, count)?;
    let layouts = vec![k.set_layout; count as usize];
    let info = vk::DescriptorSetAllocateInfo::default()
        .descriptor_pool(k.pool)
        .set_layouts(&layouts);
    k.sets = unsafe { k.device.raw.allocate_descriptor_sets(&info) }
        .map_err(|e| failure("allocate environment compute sets", e))?;
    let views = std::iter::once(diffuse.mips[0])
        .chain(specular.mips.iter().copied())
        .chain(std::iter::once(lut.mips[0]));
    for (set, view) in k.sets.iter().zip(views) {
        write::set(k.device, *set, source, view);
    }
    Ok(())
}
