//! Value construction and result inspection.
use super::*;
pub fn map(fields: Vec<(&str, Value)>) -> Value {
    Value::Map(Rc::new(RefCell::new(
        fields.into_iter().map(|(k, v)| (k.into(), v)).collect(),
    )))
}
pub fn text(value: &str) -> Value {
    Value::Str(Rc::new(value.into()))
}
pub fn bytes(value: &[u8]) -> Value {
    Value::Bytes(Rc::new(RefCell::new(value.to_vec())))
}
pub fn field(value: &Value, key: &str) -> Value {
    let Value::Map(fields) = value else {
        panic!("expected map")
    };
    fields.borrow().get(key).cloned().unwrap_or(Value::Nil)
}
pub fn rgba(value: &Value, key: &str) -> Vec<u8> {
    let Value::Bytes(bytes) = field(value, key) else {
        panic!("expected bytes")
    };
    bytes.borrow().clone()
}
