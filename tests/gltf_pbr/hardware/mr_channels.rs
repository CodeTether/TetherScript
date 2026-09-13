//! mr_channels hardware proof.
use super::*;
#[test]
#[ignore = "requires real Vulkan GPU"]
fn metallic_roughness_map_is_linear_and_uses_green_blue() {
    let model = model();
    let opts = options();
    let p = pbr(&model);
    set(&p, "metallicFactor", number(1.));
    set(&p, "baseColorFactor", json("[0.6,0.2,0.05,1]"));
    set(
        &p,
        "metallicRoughnessTexture",
        attach(&model, &opts, include_bytes!("../mr.png")),
    );
    assert_rgb(
        pixel(&call(&model, &opts).unwrap()),
        sample(
            [0.6, 0.2, 0.05],
            64. / 255.,
            128. / 255.,
            [0., 0., 1.],
            [0., 0., 1.],
        ),
    );
}
