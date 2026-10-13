//! Create bounded images/samplers, upload their texels, then write descriptor sets.
use super::*;
pub(super) fn new<'a>(
    device: &'a Device,
    textures: &[Texture],
    materials: &[crate::gpu::gltf::material::Material],
    environment: Option<&crate::gpu::gltf::environment::Environment>,
) -> Result<Textures<'a>, String> {
    let mut result = Textures {
        device,
        images: vec![],
        environment: None,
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
    if let Some(source) = environment {
        result.environment = Some(super::super::environment::Environment::new(device, source)?);
    }
    descriptors::create(&mut result, materials)?;
    Ok(result)
}
