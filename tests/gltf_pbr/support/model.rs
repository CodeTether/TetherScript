//! Full-screen planar fixture and explicit linear-light preview settings.
use super::*;
pub fn model() -> Value {
    let v = json(include_str!("../../gltf_textures/quad.gltf"));
    set(&v, "images", json("[]"));
    set(&v, "textures", json("[]"));
    set(&pbr(&v), "baseColorTexture", Value::Nil);
    set(&pbr(&v), "metallicFactor", number(0.));
    set(&pbr(&v), "roughnessFactor", number(1.));
    v
}
pub fn material(v: &Value) -> Value {
    first(field(v, "materials"))
}
pub fn pbr(v: &Value) -> Value {
    field(&material(v), "pbrMetallicRoughness")
}
pub fn options() -> Value {
    map(vec![
        ("width", Value::Int(64)),
        ("height", Value::Int(64)),
        ("eye", json("[0,0,1]")),
        ("target", json("[0,0,0]")),
        ("fov", number(90.)),
        ("light_direction", json("[0,0,1]")),
        ("light_intensity", number(1.)),
        ("ambient", number(0.)),
        ("images", map(vec![])),
    ])
}
