//! JPEG bufferView images are decoded and sampled on real hardware.
use super::*;

#[test]
#[ignore = "requires real Vulkan GPU"]
fn embedded_jpeg_glb_renders_a_nonempty_model() {
    let options = map(vec![
        ("width", Value::Int(128)),
        ("height", Value::Int(128)),
    ]);
    let image = render_data(
        bytes(include_bytes!("../../../examples/gltf_textured_jpeg.glb")),
        &options,
        16 * 1024 * 1024,
    )
    .unwrap();
    assert_eq!(field(&image, "triangles"), Value::Int(2340));
    let external =
        tetherscript::json::parse(&text(include_str!("../../../examples/gltf_textured.gltf")))
            .unwrap();
    set(&image_descriptor(&external), "mimeType", text("image/jpeg"));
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
            bytes(include_bytes!("../../../examples/gltf_gradient.jpg")),
        )]),
    );
    assert_eq!(
        data(&image, "rgba"),
        data(
            &render(&external, &options, 16 * 1024 * 1024).unwrap(),
            "rgba"
        )
    );
    let rgba = data(&image, "rgba");
    let background = &rgba[..4];
    assert!(rgba.chunks_exact(4).filter(|p| *p != background).count() > 2000);
    std::fs::create_dir_all("artifacts").unwrap();
    std::fs::write("artifacts/gltf-jpeg-texture-proof.png", data(&image, "png")).unwrap();
}
