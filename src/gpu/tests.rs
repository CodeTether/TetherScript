//! Grant validation is testable without a loader, driver, or GPU.
use super::*;
use crate::value::Value;
use std::{cell::RefCell, collections::HashMap, rc::Rc};

#[test]
fn fill_rejects_invalid_shapes_and_bounds_before_driver_access() {
    for args in [
        vec![],
        vec![Value::Int(1)],
        vec![Value::Int(-1), Value::Int(0)],
        vec![Value::Int(5), Value::Int(0)],
        vec![Value::Int(1), Value::Int(-1)],
        vec![Value::Int(1), Value::Int(i64::MAX)],
        vec![Value::Bool(true), Value::Int(0)],
    ] {
        assert!(params::fill(&args, 4).is_err());
    }
    assert_eq!(
        params::fill(&[Value::Int(4), Value::Int(u32::MAX as i64)], 4).unwrap(),
        (4, u32::MAX)
    );
}

#[test]
fn narrowing_cannot_expand_payload_limits_or_select_another_device() {
    let parent = GpuAuthority::new(3);
    let map = |key: &str, value| {
        Value::Map(Rc::new(RefCell::new(HashMap::from([(
            key.into(),
            Value::Int(value),
        )]))))
    };
    let child = narrow::grant(&parent, &map("max_words", 4)).unwrap();
    assert_eq!((child.device, child.max_words), (3, 4));
    assert!(narrow::grant(&child, &map("max_words", 5)).is_err());
    assert!(narrow::grant(&parent, &map("device", 0)).is_err());
    assert!(narrow::grant(&parent, &map("max_words", -1)).is_err());
}

#[test]
fn zero_fill_never_opens_a_driver() {
    assert!(fill::run(usize::MAX, 0, 7).unwrap().is_empty());
}

mod texture_limits;
