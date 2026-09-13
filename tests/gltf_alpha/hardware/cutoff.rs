//! cutoff hardware coverage.
use super::*;
#[test]
#[ignore = "requires real Vulkan GPU"]
fn mask_cutoff_equality_and_opaque_ignoring_alpha() {
    let model = model();
    let opts = options();
    set(&material(&model, 1), "alphaMode", text("MASK"));
    assert_rgb(pixel(&call(&model, &opts).unwrap(), 32, 32), [1., 0., 0.]);
    set(&material(&model, 1), "alphaCutoff", number(0.5001));
    assert_rgb(pixel(&call(&model, &opts).unwrap(), 32, 32), [0., 0., 1.]);
    set(&material(&model, 1), "alphaCutoff", number(0.));
    set(&pbr(&model, 1), "baseColorFactor", json("[1,0,0,0]"));
    assert_rgb(pixel(&call(&model, &opts).unwrap(), 32, 32), [1., 0., 0.]);
    set(&material(&model, 1), "alphaMode", text("OPAQUE"));
    texture(&model, &opts, include_bytes!("../quarter.png"));
    assert_rgb(pixel(&call(&model, &opts).unwrap(), 32, 32), [1., 0., 0.]);
}
