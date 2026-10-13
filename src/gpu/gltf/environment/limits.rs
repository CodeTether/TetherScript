//! Fixed preparation resolutions and charged float-image payloads.
pub(in crate::gpu) const PREFILTER_WIDTH: u32 = 256;
pub(in crate::gpu) const PREFILTER_HEIGHT: u32 = 128;
pub(in crate::gpu) const PREFILTER_LEVELS: u32 = 6;
pub(in crate::gpu) const DIFFUSE_WIDTH: u32 = 32;
pub(in crate::gpu) const DIFFUSE_HEIGHT: u32 = 16;
pub(in crate::gpu) const LUT_SIZE: u32 = 64;
pub(in crate::gpu) fn prepared_bytes() -> usize {
    let (mut w, mut h, mut n) = (PREFILTER_WIDTH, PREFILTER_HEIGHT, 0);
    for _ in 0..PREFILTER_LEVELS {
        n += w * h * 16;
        w = (w / 2).max(1);
        h = (h / 2).max(1);
    }
    (n + DIFFUSE_WIDTH * DIFFUSE_HEIGHT * 16 + LUT_SIZE * LUT_SIZE * 16) as usize
}
