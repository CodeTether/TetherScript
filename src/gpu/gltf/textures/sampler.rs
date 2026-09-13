//! glTF numeric sampler enums become explicit native states.
use super::*;
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::gpu) enum Filter {
    Nearest,
    Linear,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::gpu) enum Mip {
    None,
    Nearest,
    Linear,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::gpu) enum Wrap {
    Repeat,
    Clamp,
    Mirror,
}
pub(in crate::gpu) struct Sampler {
    pub mag: Filter,
    pub min: Filter,
    pub mip: Mip,
    pub s: Wrap,
    pub t: Wrap,
}
impl Sampler {
    pub(super) fn white() -> Self {
        Self {
            mag: Filter::Nearest,
            min: Filter::Nearest,
            mip: Mip::None,
            s: Wrap::Clamp,
            t: Wrap::Clamp,
        }
    }
}
mod parse;
