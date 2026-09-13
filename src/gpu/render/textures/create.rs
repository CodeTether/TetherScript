//! Create bounded images/samplers, upload their texels, then write descriptor sets.
use super::*;
pub(super) fn new<'a>(
    device: &'a Device,
    textures: &[Texture],
    materials: &[crate::gpu::gltf::material::Material],
) -> Result<Textures<'a>, String> {
    let mut result = Textures {
        device,
        images: vec![],
        pool: vk::DescriptorPool::null(),
        layout: vk::DescriptorSetLayout::null(),
        sets: vec![],
    };
    let mut remaining = 33 * 1024 * 1024u64;
    for texture in textures {
        let image = Image::new(device, texture, &mut remaining)?;
        upload::texture(device, &image, texture)?;
        result.images.push(image);
    }
    descriptors::create(&mut result, materials)?;
    Ok(result)
}
