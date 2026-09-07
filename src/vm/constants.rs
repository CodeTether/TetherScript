//! Fresh constant evaluation keeps literal allocation identities independent.
use super::*;
pub(super) fn clone_const_value(value: &Value) -> Value {
    match value {
        Value::Str(text) => Value::Str(Rc::new(text.to_string())),
        Value::Bytes(bytes) => Value::Bytes(Rc::new(RefCell::new(bytes.borrow().clone()))),
        other => other.clone(),
    }
}
