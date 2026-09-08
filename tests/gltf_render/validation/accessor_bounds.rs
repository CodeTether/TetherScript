//! validation regression case.
use super::*;
#[test]
fn malformed_accessor_bounds_are_rejected_without_opening_a_device() {
    let model = fixture();
    let Value::List(accessors) = field(&model, "accessors") else {
        panic!("accessors")
    };
    let Value::Map(accessor) = &accessors.borrow()[0] else {
        panic!("accessor")
    };
    accessor
        .borrow_mut()
        .insert("count".into(), Value::Int(100));
    assert!(call(encoded(&model), options(64))
        .unwrap_err()
        .contains("bounds"));
}
