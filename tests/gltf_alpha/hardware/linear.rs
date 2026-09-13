//! linear hardware coverage.
use super::*;
#[test]
#[ignore = "requires real Vulkan GPU"]
fn blend_is_linear_light_and_opaque_phase_is_first() {
    let model = model();
    let opts = options();
    let image = call(&model, &opts).unwrap();
    assert_rgb(pixel(&image, 32, 32), [0.5, 0., 0.5]);
    order(&model, "[0,1]");
    assert_eq!(
        data(&image, "rgba"),
        data(&call(&model, &opts).unwrap(), "rgba")
    );
}
