//! Invalid materials/light settings fail before allocating any GPU resources.
use super::support::*;

#[test]
fn material_factors_and_light_settings_are_bounded() {
    for (name, value) in [("metallicFactor", -0.1), ("roughnessFactor", 1.1)] {
        let model = model();
        set(&pbr(&model), name, number(value));
        assert!(call(&model, &options()).unwrap_err().contains(name));
    }
    for (name, value) in [
        ("ambient", -1.),
        ("exposure", 17.),
        ("light_intensity", 101.),
    ] {
        let opts = options();
        set(&opts, name, number(value));
        assert!(call(&model(), &opts).unwrap_err().contains(name));
    }
}

#[test]
fn singular_transforms_and_bad_normal_counts_are_errors() {
    let model = model();
    set(&first(field(&model, "nodes")), "scale", json("[0,1,1]"));
    assert!(call(&model, &options())
        .unwrap_err()
        .contains("normal transform"));
    set(&first(field(&model, "nodes")), "scale", json("[1,1,1]"));
    let primitive = first(field(&first(field(&model, "meshes")), "primitives"));
    set(&field(&primitive, "attributes"), "NORMAL", Value::Int(1));
    assert!(call(&model, &options()).unwrap_err().contains("NORMAL"));
}

#[test]
fn unknown_alpha_modes_stay_explicit_errors() {
    for mode in ["ADDITIVE", "blend"] {
        let model = model();
        set(&material(&model), "alphaMode", text(mode));
        assert!(call(&model, &options()).unwrap_err().contains("alphaMode"));
    }
}
