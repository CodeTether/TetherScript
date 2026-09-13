//! color_roles hardware proof.
use super::*;
#[test]
#[ignore = "requires real Vulkan GPU"]
fn same_texture_in_color_and_data_roles_does_not_alias_formats() {
    let model = model();
    let opts = options();
    let p = pbr(&model);
    let binding = attach(&model, &opts, include_bytes!("../shared.png"));
    set(&p, "baseColorTexture", binding.clone());
    set(&p, "metallicRoughnessTexture", binding);
    set(&p, "metallicFactor", number(1.));
    let linear = |v: f64| ((v + 0.055) / 1.055).powf(2.4);
    assert_rgb(
        pixel(&call(&model, &opts).unwrap()),
        sample(
            [linear(128. / 255.), linear(128. / 255.), linear(64. / 255.)],
            64. / 255.,
            128. / 255.,
            [0., 0., 1.],
            [0., 0., 1.],
        ),
    );
}
