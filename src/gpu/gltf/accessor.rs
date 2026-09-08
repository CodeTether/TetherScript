//! Accessor ranges honor bufferView offsets, strides, component types and counts.
use super::{component, json::*, Asset};
use crate::value::Value;
mod create;
mod span;
mod view;
pub(super) struct Accessor<'a> {
    bytes: &'a [u8],
    stride: usize,
    width: usize,
    pub count: usize,
    pub kind: usize,
    pub components: usize,
    pub normalized: bool,
}
impl<'a> Accessor<'a> {
    pub(super) fn values(&self, i: usize) -> Result<Vec<f32>, String> {
        let raw = self.raw(i)?;
        let unit = component::size(self.kind)?;
        raw.chunks_exact(unit)
            .map(|v| component::read(v, self.kind, self.normalized))
            .collect()
    }
    pub(super) fn index(&self, i: usize) -> Result<usize, String> {
        if self.normalized {
            return Err("gltf: index accessors cannot be normalized".into());
        }
        component::unsigned(self.raw(i)?, self.kind)
    }
    fn raw(&self, i: usize) -> Result<&[u8], String> {
        if i >= self.count {
            return Err("gltf: vertex index out of range".into());
        }
        Ok(&self.bytes[i * self.stride..i * self.stride + self.width])
    }
}
