//! One bounded compute dispatch and its explicit push constants.
use super::*;
pub(super) fn run(
    k: &Kernel<'_>,
    t: &Transfer<'_>,
    set: usize,
    mode: u32,
    w: u32,
    h: u32,
    rough: f32,
) {
    let values = [mode, w, h, rough.to_bits()];
    let bytes = values
        .into_iter()
        .flat_map(u32::to_ne_bytes)
        .collect::<Vec<_>>();
    unsafe {
        k.device.raw.cmd_bind_descriptor_sets(
            t.command,
            vk::PipelineBindPoint::COMPUTE,
            k.layout,
            0,
            &[k.sets[set]],
            &[],
        );
        k.device.raw.cmd_push_constants(
            t.command,
            k.layout,
            vk::ShaderStageFlags::COMPUTE,
            0,
            &bytes,
        );
        k.device
            .raw
            .cmd_dispatch(t.command, w.div_ceil(8), h.div_ceil(8), 1);
    }
}
