//! Reproducible full-screen quad and caller-supplied image resources.
use super::*;
pub fn model() -> Value {
    tetherscript::json::parse(&text(include_str!("../quad.gltf"))).unwrap()
}
pub fn options(image: &[u8]) -> Value {
    let vector = |s: &str| tetherscript::json::parse(&text(s)).unwrap();
    map(vec![
        ("width", Value::Int(64)),
        ("height", Value::Int(64)),
        ("eye", vector("[0,0,1]")),
        ("target", vector("[0,0,0]")),
        ("fov", Value::Int(90)),
        ("unlit", Value::Bool(true)),
        ("images", map(vec![("image.png", bytes(image))])),
    ])
}
pub fn sampler(model: &Value, key: &str, value: i64) {
    set(
        &element(field(model, "samplers"), 0),
        key,
        Value::Int(value),
    );
}
pub fn image_descriptor(model: &Value) -> Value {
    element(field(model, "images"), 0)
}
pub fn factor(model: &Value, values: &str) {
    let pbr = field(
        &element(field(model, "materials"), 0),
        "pbrMetallicRoughness",
    );
    set(
        &pbr,
        "baseColorFactor",
        tetherscript::json::parse(&text(values)).unwrap(),
    );
}
