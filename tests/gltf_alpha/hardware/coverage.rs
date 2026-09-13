//! coverage hardware coverage.
use super::*;
#[test]
#[ignore = "requires real Vulkan GPU"]
fn material_texture_and_vertex_alpha_multiply() {
    let model = model();
    let opts = options();
    texture(&model, &opts, include_bytes!("../quarter.png"));
    colors(&model, &opts, 0.5);
    let a = 0.5 * 0.5 * 64. / 255.;
    assert_rgb(
        pixel(&call(&model, &opts).unwrap(), 32, 32),
        [a, 0., 1. - a],
    );
}
