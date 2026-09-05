//! Scalars bypass heap tracking even outside a scope.
use super::*;
#[test]
fn copy_scalars_do_not_need_a_scope() {
    assert!(BorrowScopes::default()
        .hold(Value::Int(1), true, "n")
        .is_ok());
}
