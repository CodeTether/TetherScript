//! An opaque blue backdrop and a front panel, submitted in the wrong input order.
use super::*;
pub fn model() -> Value {
    json(include_str!("../panels.gltf"))
}
pub fn options() -> Value {
    map(vec![
        ("width", Value::Int(64)),
        ("height", Value::Int(64)),
        ("eye", json("[0,0,1]")),
        ("target", json("[0,0,0]")),
        ("fov", number(90.)),
        ("unlit", Value::Bool(true)),
        ("images", map(vec![])),
    ])
}
pub fn material(model: &Value, i: usize) -> Value {
    item(field(model, "materials"), i)
}
pub fn pbr(model: &Value, i: usize) -> Value {
    field(&material(model, i), "pbrMetallicRoughness")
}
pub fn node(model: &Value, i: usize) -> Value {
    item(field(model, "nodes"), i)
}
pub fn order(model: &Value, order: &str) {
    set(&item(field(model, "scenes"), 0), "nodes", json(order));
}
pub fn texture(model: &Value, opts: &Value, image: &[u8]) {
    set(model, "images", json("[{\"uri\":\"alpha.png\"}]"));
    set(model, "textures", json("[{\"source\":0,\"sampler\":0}]"));
    set(&field(opts, "images"), "alpha.png", bytes(image));
    set(&pbr(model, 1), "baseColorTexture", json("{\"index\":0}"));
}
