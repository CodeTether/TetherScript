//! CPU loader/math validation; these tests never open a Vulkan device.
use super::*;
use std::{cell::RefCell, rc::Rc};

#[test]
fn loads_the_indexed_transformed_glb_scene() {
    let data = Value::Bytes(Rc::new(RefCell::new(
        include_bytes!("../../../examples/gltf_scene.glb").to_vec(),
    )));
    let model = load(&data, &Value::Nil, 3000, 16 * 1024 * 1024).unwrap();
    assert_eq!(model.triangles, 2340);
    assert_eq!(model.vertices.len(), 7020);
    assert!(model
        .vertices
        .iter()
        .all(|v| v.position.iter().all(|n| n.is_finite())));
    assert!(load(&data, &Value::Nil, 100, 16 * 1024 * 1024)
        .err()
        .unwrap()
        .contains("grant"));
}

#[test]
fn quaternion_scale_and_translation_follow_gltf_column_major_order() {
    let node = crate::json::parse_str(
        r#"{"translation":[3,4,5],"scale":[2,3,4],"rotation":[0,0,0.70710678,0.70710678]}"#,
    )
    .unwrap();
    let point = matrix::point(transform::local(&node).unwrap(), [1., 0., 0.]).unwrap();
    for (actual, expected) in point.into_iter().zip([3., 6., 5.]) {
        assert!((actual - expected).abs() < 0.00001);
    }
}

#[test]
fn truncated_glb_and_excessive_json_nesting_are_named() {
    let data = Value::Bytes(Rc::new(RefCell::new(b"glTF".to_vec())));
    assert!(container::parse(&data).is_err());
    let nested = Value::Str(Rc::new(format!("{}0{}", "[".repeat(129), "]".repeat(129))));
    let error = container::parse(&nested).err().unwrap();
    assert!(error.contains("nesting"));
}

#[test]
fn quotes_and_escapes_do_not_count_as_json_nesting() {
    depth::check(r#"{"text":"[\\\"{", "array":[1]}"#).unwrap();
}
