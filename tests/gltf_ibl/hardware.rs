//! Explicit real-GPU IBL checks; CPU fixtures supply radiance, not shaded images.
use super::support::*;
const BUDGET: usize = 16 * 1024 * 1024;

#[test]
#[ignore = "requires real Vulkan GPU"]
fn constant_hdr_reflections_preserve_energy_above_one() {
    let model = model();
    let opts = options(&constant([128, 32, 8, 131])); // linear RGB = 4,1,0.25
    let image = call(&model, &opts, BUDGET).unwrap();
    approx(pixel(&image), [231, 188, 124], 4);
    set(&opts, "environment_intensity", Value::Float(2.));
    approx(
        pixel(&call(&model, &opts, BUDGET).unwrap()),
        [242, 213, 156],
        4,
    );
    set(&opts, "environment_intensity", Value::Float(0.));
    approx(pixel(&call(&model, &opts, BUDGET).unwrap()), [0, 0, 0], 0);
}

#[test]
#[ignore = "requires real Vulkan GPU"]
fn constant_diffuse_irradiance_does_not_gain_an_extra_pi() {
    let model = model();
    let opts = options(&constant([128, 128, 128, 129]));
    set(&pbr(&model), "metallicFactor", Value::Float(0.));
    set(&pbr(&model), "roughnessFactor", Value::Float(1.));
    approx(
        pixel(&call(&model, &opts, BUDGET).unwrap()),
        [186, 186, 186],
        4,
    );
}

#[test]
#[ignore = "requires real Vulkan GPU"]
fn rotation_changes_reflections_and_full_turn_is_identical() {
    let model = model();
    let opts = options(&hemispheres());
    let original = call(&model, &opts, BUDGET).unwrap();
    approx(pixel(&original), [188, 0, 0], 4);
    set(&opts, "environment_rotation", Value::Float(180.));
    approx(pixel(&call(&model, &opts, BUDGET).unwrap()), [0, 0, 188], 4);
    set(&opts, "environment_rotation", Value::Float(360.));
    assert_eq!(
        data(&original, "rgba"),
        data(&call(&model, &opts, BUDGET).unwrap(), "rgba")
    );
}

#[test]
#[ignore = "requires real Vulkan GPU"]
fn roughness_prefilter_spreads_a_small_bright_source() {
    let model = model();
    let opts = options(&bright_patch());
    let sharp = pixel(&call(&model, &opts, BUDGET).unwrap());
    set(&pbr(&model), "roughnessFactor", Value::Float(1.));
    let rough = pixel(&call(&model, &opts, BUDGET).unwrap());
    assert!(
        sharp[0] > 225 && rough[0] < sharp[0] - 30 && rough[0] > 10,
        "sharp={sharp:?}, rough={rough:?}"
    );
}

#[test]
#[ignore = "requires real Vulkan GPU"]
fn environment_does_not_light_unlit_materials() {
    let model = model();
    let opts = options(&constant([128, 32, 8, 131]));
    set(&opts, "unlit", Value::Bool(true));
    let with = call(&model, &opts, BUDGET).unwrap();
    set(&opts, "environment", Value::Nil);
    assert_eq!(
        data(&with, "rgba"),
        data(&call(&model, &opts, 0).unwrap(), "rgba")
    );
}

#[test]
#[ignore = "requires real Vulkan GPU"]
fn repeated_environment_preparation_releases_operation_resources() {
    let model = model();
    let opts = options(&constant([128, 128, 128, 129]));
    for _ in 0..8 {
        approx(
            pixel(&call(&model, &opts, BUDGET).unwrap()),
            [188, 188, 188],
            4,
        );
    }
}
