//! Guard lifecycle tests independent of either execution engine.
use super::*;
use crate::value::Value;

#[test]
fn scopes_pin_allocations_and_release_only_their_own_loans() {
    let runtime = BorrowScopes::default();
    let value = Rc::new(String::from("owned"));
    let weak = Rc::downgrade(&value);
    let outer = runtime.enter();
    runtime
        .hold(Value::Str(value.clone()), false, "outer")
        .unwrap();
    let inner = runtime.enter();
    runtime
        .hold(Value::Str(value.clone()), false, "inner")
        .unwrap();
    drop(inner);
    assert!(runtime
        .hold(Value::Str(value.clone()), true, "alias")
        .is_err());
    drop(value);
    assert!(weak.upgrade().is_some());
    drop(outer);
    assert!(weak.upgrade().is_none());
    assert_eq!(runtime.tracker.with_table(|table| table.tracked()), 0);
    assert!(runtime.active.borrow().is_empty());
}

#[test]
fn cleanup_accepts_forward_order_frame_destruction() {
    let runtime = BorrowScopes::default();
    let value = Value::Str(Rc::new(String::from("owned")));
    let outer = runtime.enter();
    runtime.hold(value.clone(), false, "outer").unwrap();
    let inner = runtime.enter();
    runtime.hold(value.clone(), false, "inner").unwrap();
    drop(outer);
    assert!(runtime.hold(value.clone(), true, "alias").is_err());
    drop(inner);
    let _next = runtime.enter();
    runtime.hold(value, true, "next").unwrap();
}

mod scalars;
