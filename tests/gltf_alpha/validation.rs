//! Invalid coverage settings must fail before device creation.
use super::support::*;

#[test]
fn alpha_modes_are_exact_named_values() {
    for mode in [text("blend"), text("ADDITIVE"), Value::Bool(true)] {
        let model = model();
        set(&material(&model, 1), "alphaMode", mode);
        assert!(call(&model, &options()).unwrap_err().contains("alphaMode"));
    }
}

#[test]
fn cutoff_must_be_finite_and_nonnegative() {
    for value in [number(-0.1), text("half")] {
        let model = model();
        set(&material(&model, 1), "alphaMode", text("MASK"));
        set(&material(&model, 1), "alphaCutoff", value);
        assert!(call(&model, &options())
            .unwrap_err()
            .contains("alphaCutoff"));
    }
}
