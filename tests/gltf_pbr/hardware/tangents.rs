//! Authored tangent handedness matches the generated UV frame.
use super::*;

#[test]
#[ignore = "requires real Vulkan GPU"]
fn authored_tangent_sign_controls_normal_map_orientation() {
    let model = model();
    let opts = options();
    set(&opts, "light_direction", json("[0,-1,0]"));
    set(
        &material(&model),
        "normalTexture",
        attach(&model, &opts, include_bytes!("../normal-y.png")),
    );
    let generated = data(&call(&model, &opts).unwrap(), "rgba");
    stream(&model, &opts, "NORMAL", 3, [0., 0., 1.].repeat(4));
    stream(&model, &opts, "TANGENT", 4, [1., 0., 0., -1.].repeat(4));
    let authored = call(&model, &opts).unwrap();
    assert_eq!(generated, data(&authored, "rgba"));
    assert!(pixel(&authored)[0] > 100);
    // A second tangent stream with +1 reverses the bitangent.
    stream(&model, &opts, "TANGENT", 4, [1., 0., 0., 1.].repeat(4));
    assert!(pixel(&call(&model, &opts).unwrap())[0] < 3);
}
