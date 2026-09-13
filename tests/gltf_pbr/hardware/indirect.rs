//! indirect hardware proof.
use super::*;
#[test]
#[ignore = "requires real Vulkan GPU"]
fn emissive_is_srgb_and_occlusion_only_attenuates_ambient() {
    let model = model();
    let opts = options();
    set(&opts, "light_intensity", number(0.));
    set(&material(&model), "emissiveFactor", json("[1,1,1]"));
    set(
        &material(&model),
        "emissiveTexture",
        attach(&model, &opts, include_bytes!("../gray.png")),
    );
    let linear = ((128. / 255. + 0.055f64) / 1.055).powf(2.4);
    assert_rgb(
        pixel(&call(&model, &opts).unwrap()),
        [srgb(linear / (1. + linear)); 3],
    );
    set(&material(&model), "emissiveFactor", json("[0,0,0]"));
    set(&opts, "ambient", number(0.5));
    let ao = attach(&model, &opts, include_bytes!("../occlusion.png"));
    set(&material(&model), "occlusionTexture", ao.clone());
    let ambient = 0.5 * 64. / 255.;
    assert_rgb(
        pixel(&call(&model, &opts).unwrap()),
        [srgb(ambient / (1. + ambient)); 3],
    );
    set(&ao, "strength", number(0.));
    assert_rgb(pixel(&call(&model, &opts).unwrap()), [srgb(0.5 / 1.5); 3]);
}
