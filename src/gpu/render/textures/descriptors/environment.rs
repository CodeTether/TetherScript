//! IBL samplers always have valid descriptors; absent environments never execute IBL.
use super::*;
pub(super) fn write(t: &Textures<'_>) {
    for set in &t.sets {
        for channel in 0..3 {
            let (sampler, view) = if let Some(env) = &t.environment {
                let image = match channel {
                    0 => &env.diffuse,
                    1 => &env.specular,
                    _ => &env.lut,
                };
                (image.sampler, image.view)
            } else {
                (t.images[0].sampler, t.images[0].view)
            };
            let info = [vk::DescriptorImageInfo::default()
                .sampler(sampler)
                .image_view(view)
                .image_layout(vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL)];
            let write = [vk::WriteDescriptorSet::default()
                .dst_set(*set)
                .dst_binding(5 + channel)
                .descriptor_type(vk::DescriptorType::COMBINED_IMAGE_SAMPLER)
                .image_info(&info)];
            unsafe {
                t.device.raw.update_descriptor_sets(&write, &[]);
            }
        }
    }
}
