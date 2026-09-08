//! hardware regression case.
use super::*;
#[test]
#[ignore = "requires granted Vulkan hardware; run --ignored explicitly"]
fn depth_test_keeps_near_geometry_independent_of_draw_order() {
    let model = fixture();
    let near_first = call(encoded(&model), options(64)).unwrap();
    let pixels = rgba(&near_first, "rgba");
    assert_eq!(
        &pixels[(32 * 64 + 32) * 4..(32 * 64 + 32) * 4 + 4],
        &[0, 255, 0, 255]
    );
    let Value::List(scenes) = field(&model, "scenes") else {
        panic!("scenes")
    };
    let Value::Map(scene) = &scenes.borrow()[0] else {
        panic!("scene")
    };
    scene.borrow_mut().insert(
        "nodes".into(),
        tetherscript::json::parse(&text("[1,0]")).unwrap(),
    );
    let far_first = call(encoded(&model), options(64)).unwrap();
    assert_eq!(
        pixels,
        rgba(&far_first, "rgba"),
        "depth must win over submission order"
    );
    std::fs::create_dir_all("artifacts").unwrap();
    std::fs::write("artifacts/gltf-depth-proof.png", rgba(&near_first, "png")).unwrap();
}
