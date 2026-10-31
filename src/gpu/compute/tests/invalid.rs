//! Named malformed-input diagnostics precede all device access.
use super::*;
#[test]
fn rejects_wrong_arity_types_lengths_and_nonfinite_numbers() {
    for args in [
        vec![],
        vec![list(vec![])],
        vec![Value::Int(0), list(vec![])],
        vec![list(vec![]), list(vec![]), list(vec![])],
    ] {
        assert!(params::encode(&args, 3)
            .unwrap_err()
            .contains("two numeric lists"));
    }
    assert!(
        params::encode(&[list(vec![Value::Int(0)]), list(vec![])], 3)
            .unwrap_err()
            .contains("length mismatch")
    );
    for value in [
        Value::Bool(true),
        Value::Nil,
        list(vec![]),
        Value::Float(f64::NAN),
        Value::Float(f64::INFINITY),
        Value::Float(f64::NEG_INFINITY),
        Value::Float(f64::MAX),
    ] {
        for side in 0..2 {
            let mut args = [list(vec![Value::Int(0)]), list(vec![Value::Int(0)])];
            args[side] = list(vec![value.clone()]);
            let error = params::encode(&args, 3).unwrap_err();
            let name = if side == 0 { "left" } else { "right" };
            assert!(error.contains(&format!("{name}[0]")), "{error}");
        }
    }
    let bad = list(vec![Value::Nil]);
    assert!(params::encode(&[bad.clone(), bad], 0)
        .unwrap_err()
        .contains("grant limit 0"));
}
