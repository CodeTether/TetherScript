//! uv regression coverage.
use super::*;
#[test]
#[ignore = "requires real Vulkan GPU"]
fn png_uv_origin_and_normalized_uvs_match() {
    let model = model();
    let options = options(include_bytes!("../quadrants.png"));
    let image = render(&model, &options, BUDGET).unwrap();
    assert_eq!(pixel(&image, 16, 16), [255, 0, 0, 255]);
    assert_eq!(pixel(&image, 48, 16), [0, 255, 0, 255]);
    assert_eq!(pixel(&image, 16, 48), [0, 0, 255, 255]);
    assert_eq!(pixel(&image, 48, 48), [255, 255, 255, 255]);
    uv(&model, &[[0., 0.], [1., 0.], [1., 1.], [0., 1.]], true);
    let normalized = render(&model, &options, BUDGET).unwrap();
    assert_eq!(data(&image, "rgba"), data(&normalized, "rgba"));
    std::fs::create_dir_all("artifacts").unwrap();
    std::fs::write("artifacts/gltf-texture-uv-proof.png", data(&image, "png")).unwrap();
}
