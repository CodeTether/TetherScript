//! Invalid environment requests fail before hardware selection or allocation.
use super::support::*;
const BUDGET: usize = 16 * 1024 * 1024;

#[test]
fn malformed_hdr_and_disabled_or_small_budgets_are_rejected() {
    let model = model();
    let opts = options(b"not a Radiance HDR image");
    assert!(call(&model, &opts, BUDGET).is_err());
    let opts = options(&constant([128, 128, 128, 129]));
    assert!(call(&model, &opts, 0).unwrap_err().contains("disabled"));
    assert!(call(&model, &opts, 16)
        .unwrap_err()
        .contains("exceeding grant"));
    set(&opts, "environment", Value::Int(1));
    assert!(call(&model, &opts, BUDGET)
        .unwrap_err()
        .contains("HDR bytes"));
}

#[test]
fn environment_intensity_requires_a_finite_bounded_number() {
    let model = model();
    for intensity in [-1., 33., f64::NAN, f64::INFINITY] {
        let opts = options(&constant([128, 128, 128, 129]));
        set(&opts, "environment_intensity", Value::Float(intensity));
        assert!(call(&model, &opts, BUDGET)
            .unwrap_err()
            .contains("environment_intensity"));
    }
}

#[test]
fn environment_rotation_rejects_non_numeric_or_non_finite_values() {
    let model = model();
    for rotation in [
        text("90"),
        Value::Float(f64::NAN),
        Value::Float(f64::INFINITY),
    ] {
        let opts = options(&constant([128, 128, 128, 129]));
        set(&opts, "environment_rotation", rotation);
        assert!(call(&model, &opts, BUDGET)
            .unwrap_err()
            .contains("environment_rotation"));
    }
}

#[test]
fn environment_narrowing_cannot_expand_parent_authority() {
    use tetherscript::{capability::Authority, gpu::GpuAuthority};
    let parent = GpuAuthority::new(0)
        .narrow(&json(r#"{"max_environment_bytes":1024}"#))
        .unwrap();
    assert!(parent
        .narrow(&json(r#"{"max_environment_bytes":1025}"#))
        .is_err());
    assert!(parent
        .narrow(&json(r#"{"max_environment_bytes":-1}"#))
        .is_err());
    assert!(parent
        .narrow(&json(r#"{"max_environment_bytes":0}"#))
        .is_ok());
}
