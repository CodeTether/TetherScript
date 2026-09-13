//! Referenced base-color images and samplers, bounded before GPU allocation.
mod collect;
mod decode;
mod sampler;
mod source;
use super::{json::*, Asset, Triangle};
use crate::value::Value;
pub(in crate::gpu) use sampler::{Filter, Mip, Sampler, Wrap};
pub(in crate::gpu) struct Texture {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
    pub sampler: Sampler,
    pub levels: u32,
    pub srgb: bool,
}
pub(super) fn load(
    asset: &Asset,
    triangles: &mut [Triangle],
    options: &Value,
    budget: usize,
) -> Result<Vec<Texture>, String> {
    collect::load(asset, triangles, options, budget)
}
impl Texture {
    pub(super) fn white() -> Self {
        Self {
            width: 1,
            height: 1,
            pixels: vec![255; 4],
            sampler: Sampler::white(),
            levels: 1,
            srgb: true,
        }
    }
}

#[cfg(test)]
mod tests;
