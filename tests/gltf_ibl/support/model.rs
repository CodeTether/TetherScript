//! A front-facing quad separates environment response from camera/material effects.
use super::*;
pub fn model() -> Value {
    let model = json(include_str!("../../gltf_textures/quad.gltf"));
    set(&pbr(&model), "baseColorTexture", Value::Nil);
    set(&pbr(&model), "metallicFactor", Value::Float(1.));
    set(&pbr(&model), "roughnessFactor", Value::Float(0.));
    model
}
pub fn pbr(model: &Value) -> Value {
    field(&first(field(model, "materials")), "pbrMetallicRoughness")
}
pub fn options(environment: &[u8]) -> Value {
    let opts = json(
        r#"{"width":64,"height":64,"eye":[0,0,1],"target":[0,0,0],"fov":90,"light_intensity":0,"ambient":0}"#,
    );
    set(&opts, "environment", bytes(environment));
    opts
}
pub fn approx(actual: [u8; 4], expected: [u8; 3], tolerance: i32) {
    for (a, b) in actual[..3].iter().zip(expected) {
        assert!(
            (i32::from(*a) - i32::from(b)).abs() <= tolerance,
            "actual={actual:?}, expected={expected:?}"
        );
    }
    assert_eq!(actual[3], 255);
}
