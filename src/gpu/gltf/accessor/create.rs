//! Build a validated accessor before any component reads.
use super::*;
impl<'a> Accessor<'a> {
    pub(in crate::gpu::gltf) fn new(asset: &'a Asset, id: usize) -> Result<Self, String> {
        let a = item(&asset.root, "accessors", id)?;
        if !matches!(field(&a, "sparse"), Value::Nil) {
            return Err("gltf: sparse accessors are not supported".into());
        }
        let view = item(
            &asset.root,
            "bufferViews",
            index(&field(&a, "bufferView"), "accessor.bufferView")?,
        )?;
        let bytes = view::bytes(asset, &view)?;
        let kind = index(&field(&a, "componentType"), "componentType")?;
        let unit = component::size(kind)?;
        let components = match text(&field(&a, "type")).as_deref() {
            Some("SCALAR") => 1,
            Some("VEC2") => 2,
            Some("VEC3") => 3,
            Some("VEC4") => 4,
            _ => return Err("gltf: unsupported accessor type".into()),
        };
        let width = components * unit;
        let (offset, end, stride, count) = span::range(&a, &view, unit, width)?;
        let normalized = match field(&a, "normalized") {
            Value::Nil | Value::Bool(false) => false,
            Value::Bool(true) => true,
            _ => return Err("gltf: normalized must be boolean".into()),
        };
        if normalized && kind == 5126 {
            return Err("gltf: FLOAT accessors cannot be normalized".into());
        }
        let bytes = bytes
            .get(offset..end)
            .ok_or("gltf: accessor out of bounds")?;
        Ok(Self {
            bytes,
            stride,
            width,
            count,
            kind,
            components,
            normalized,
        })
    }
}
