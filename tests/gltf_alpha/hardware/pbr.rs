//! pbr hardware coverage.
use super::*;
#[test]
#[ignore = "requires real Vulkan GPU"]
fn lit_pbr_coverage_uses_the_same_linear_compositing_rule() {
    let model = model();
    let opts = options();
    set(&opts, "unlit", Value::Bool(false));
    set(&opts, "light_intensity", number(0.));
    set(&opts, "ambient", number(0.));
    set(
        &material(&model, 0),
        "extensions",
        json("{\"KHR_materials_unlit\":{}}"),
    );
    set(&material(&model, 1), "emissiveFactor", json("[1,0,0]"));
    assert_rgb(
        pixel(&call(&model, &opts).unwrap(), 32, 32),
        [0.25, 0., 0.5],
    );
}
