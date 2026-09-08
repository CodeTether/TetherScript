//! Deterministic scene and camera fixtures.
use super::*;
pub fn options(size: i64) -> Value {
    let vector = |values: &[i64]| {
        Value::List(Rc::new(RefCell::new(
            values.iter().map(|v| Value::Int(*v)).collect(),
        )))
    };
    map(vec![
        ("width", Value::Int(size)),
        ("height", Value::Int(size)),
        ("eye", vector(&[0, 0, 4])),
        ("target", vector(&[0, 0, 0])),
        ("unlit", Value::Bool(true)),
    ])
}
pub fn fixture() -> Value {
    tetherscript::json::parse(&text(include_str!("../depth.gltf"))).unwrap()
}
pub fn encoded(value: &Value) -> Value {
    tetherscript::json::encode(value).unwrap()
}
