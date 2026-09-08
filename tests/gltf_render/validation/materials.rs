//! validation regression case.
use super::*;
#[test]
fn texture_materials_fail_explicitly_instead_of_rendering_untextured() {
    let model = fixture();
    let Value::List(materials) = field(&model, "materials") else {
        panic!("materials")
    };
    let pbr = field(&materials.borrow()[0], "pbrMetallicRoughness");
    let Value::Map(pbr) = pbr else { panic!("pbr") };
    pbr.borrow_mut().insert(
        "baseColorTexture".into(),
        map(vec![("index", Value::Int(0))]),
    );
    assert!(call(encoded(&model), options(64))
        .unwrap_err()
        .contains("textured materials"));
}
