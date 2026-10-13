//! Dispatch bounded workgroups for diffuse, roughness levels and BRDF LUT.
use super::*;
mod dispatch;
use dispatch::run;
pub(super) fn dispatch(k: &Kernel<'_>, t: &Transfer<'_>) {
    unsafe {
        k.device
            .raw
            .cmd_bind_pipeline(t.command, vk::PipelineBindPoint::COMPUTE, k.raw);
    }
    run(k, t, 0, 0, data::DIFFUSE_WIDTH, data::DIFFUSE_HEIGHT, 0.);
    let (mut w, mut h) = (data::PREFILTER_WIDTH, data::PREFILTER_HEIGHT);
    for level in 0..data::PREFILTER_LEVELS {
        run(
            k,
            t,
            level as usize + 1,
            1,
            w,
            h,
            level as f32 / (data::PREFILTER_LEVELS - 1) as f32,
        );
        w = (w / 2).max(1);
        h = (h / 2).max(1);
    }
    run(
        k,
        t,
        k.sets.len() - 1,
        2,
        data::LUT_SIZE,
        data::LUT_SIZE,
        0.,
    );
}
