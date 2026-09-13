//! mask hardware coverage.
use super::*;
#[test]
#[ignore = "requires real Vulkan GPU"]
fn mask_discards_without_occluding_the_backdrop() {
    let model = model();
    let opts = options();
    set(&material(&model, 1), "alphaMode", text("MASK"));
    set(&pbr(&model, 1), "baseColorFactor", json("[0,1,0,1]"));
    texture(&model, &opts, include_bytes!("../cutoff.png"));
    let image = call(&model, &opts).unwrap();
    assert_rgb(pixel(&image, 16, 16), [0., 0., 1.]);
    assert_rgb(pixel(&image, 48, 16), [0., 1., 0.]);
    assert_rgb(pixel(&image, 16, 48), [0., 1., 0.]);
    assert_rgb(pixel(&image, 48, 48), [0., 0., 1.]);
    order(&model, "[0,1]");
    assert_eq!(
        data(&image, "rgba"),
        data(&call(&model, &opts).unwrap(), "rgba")
    );
    std::fs::create_dir_all("artifacts").unwrap();
    std::fs::write("artifacts/gltf-alpha-mask-proof.png", data(&image, "png")).unwrap();
}
