//! Readback result: bytes plus honest renderer/material metadata.
use crate::value::Value;
use std::{cell::RefCell, rc::Rc};
pub(super) fn value(
    width: usize,
    height: usize,
    triangles: usize,
    png: Vec<u8>,
    rgba: Vec<u8>,
    unlit: bool,
) -> Value {
    let text = |s: &str| Value::Str(Rc::new(s.into()));
    let bytes = |b| Value::Bytes(Rc::new(RefCell::new(b)));
    let fields = [
        ("backend", text("vulkan")),
        (
            "material_mode",
            text(if unlit {
                "unlit"
            } else {
                "metallic-roughness-pbr"
            }),
        ),
        ("width", Value::Int(width as i64)),
        ("height", Value::Int(height as i64)),
        ("triangles", Value::Int(triangles as i64)),
        ("png", bytes(png)),
        ("rgba", bytes(rgba)),
    ];
    Value::Map(Rc::new(RefCell::new(
        fields.into_iter().map(|(k, v)| (k.into(), v)).collect(),
    )))
}
