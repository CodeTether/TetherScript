//! occlusion hardware coverage.
use super::*;
#[test]
#[ignore = "requires real Vulkan GPU"]
fn transparent_surfaces_respect_opaque_depth_and_zero_coverage() {
    let model = model();
    let opts = options();
    set(&node(&model, 1), "translation", json("[0,0,-1]"));
    assert_rgb(pixel(&call(&model, &opts).unwrap(), 32, 32), [0., 0., 1.]);
    set(&node(&model, 1), "translation", json("[0,0,0]"));
    set(&pbr(&model, 1), "baseColorFactor", json("[1,0,0,0]"));
    assert_rgb(pixel(&call(&model, &opts).unwrap(), 32, 32), [0., 0., 1.]);
}
