//! Bind one material set and constants for each contiguous batch.
use super::*;
pub(super) fn record(
    t: &Transfer<'_>,
    pipeline: &Pipeline<'_>,
    textures: &super::super::textures::Textures<'_>,
    model: &crate::gpu::gltf::Model,
) {
    let batches = &model.batches;
    unsafe {
        for batch in batches {
            let blend =
                model.materials[batch.material].alpha == crate::gpu::gltf::material::Alpha::Blend;
            t.device.raw.cmd_bind_pipeline(
                t.command,
                vk::PipelineBindPoint::GRAPHICS,
                if blend {
                    pipeline.blended
                } else {
                    pipeline.raw
                },
            );
            super::super::material_push::write(
                t,
                pipeline.layout,
                &model.materials[batch.material],
                &model.lighting,
            );
            t.device.raw.cmd_bind_descriptor_sets(
                t.command,
                vk::PipelineBindPoint::GRAPHICS,
                pipeline.layout,
                0,
                &[textures.sets[batch.material]],
                &[],
            );
            t.device
                .raw
                .cmd_draw(t.command, batch.count, 1, batch.first, 0);
        }
    }
}
