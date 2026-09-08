//! hardware regression case.
use super::*;
#[test]
#[ignore = "requires granted Vulkan hardware; run --ignored explicitly"]
fn glb_and_gltf_with_supplied_bin_render_identically() {
    let opts = map(vec![
        ("width", Value::Int(128)),
        ("height", Value::Int(128)),
    ]);
    let glb = call(
        bytes(include_bytes!("../../../examples/gltf_scene.glb")),
        opts.clone(),
    )
    .unwrap();
    let Value::Map(fields) = &opts else {
        panic!("options")
    };
    fields.borrow_mut().insert(
        "buffers".into(),
        map(vec![(
            "gltf_scene.bin",
            bytes(include_bytes!("../../../examples/gltf_scene.bin")),
        )]),
    );
    let gltf = call(
        text(include_str!("../../../examples/gltf_scene.gltf")),
        opts,
    )
    .unwrap();
    assert_eq!(field(&glb, "triangles"), Value::Int(2340));
    assert_eq!(rgba(&glb, "rgba"), rgba(&gltf, "rgba"));
    assert!(rgba(&glb, "png").starts_with(b"\x89PNG\r\n\x1a\n"));
    std::fs::create_dir_all("artifacts").unwrap();
    std::fs::write("artifacts/gltf-json-bin-proof.png", rgba(&gltf, "png")).unwrap();
}
