//! normal_map hardware proof.
use super::*;
#[test]
#[ignore = "requires real Vulkan GPU"]
fn normal_map_scale_changes_lighting_and_zero_restores_geometric_normal() {
    let model = model();
    let opts = options();
    set(&opts, "light_direction", json("[1,0,0]"));
    let binding = attach(&model, &opts, include_bytes!("../normal-x.png"));
    set(&material(&model), "normalTexture", binding.clone());
    let tilted = pixel(&call(&model, &opts).unwrap());
    assert!(tilted[0] > 100, "{tilted:?}");
    set(&binding, "scale", number(0.));
    assert!(pixel(&call(&model, &opts).unwrap())[0] < 3);
}
