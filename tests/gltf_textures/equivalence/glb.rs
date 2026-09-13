//! glb regression coverage.
use super::*;
#[test]
#[ignore = "requires real Vulkan GPU"]
fn embedded_glb_and_external_png_render_identically() {
    let options = map(vec![
        ("width", Value::Int(128)),
        ("height", Value::Int(128)),
    ]);
    let embedded = render_data(
        bytes(include_bytes!("../../../examples/gltf_textured.glb")),
        &options,
        16 * 1024 * 1024,
    )
    .unwrap();
    set(
        &options,
        "buffers",
        map(vec![(
            "gltf_textured.bin",
            bytes(include_bytes!("../../../examples/gltf_textured.bin")),
        )]),
    );
    set(
        &options,
        "images",
        map(vec![(
            "gltf_checker.png",
            bytes(include_bytes!("../../../examples/gltf_checker.png")),
        )]),
    );
    let external = render_data(
        text(include_str!("../../../examples/gltf_textured.gltf")),
        &options,
        16 * 1024 * 1024,
    )
    .unwrap();
    assert_eq!(data(&embedded, "rgba"), data(&external, "rgba"));
    std::fs::create_dir_all("artifacts").unwrap();
    std::fs::write(
        "artifacts/gltf-texture-resource-proof.png",
        data(&external, "png"),
    )
    .unwrap();
}
