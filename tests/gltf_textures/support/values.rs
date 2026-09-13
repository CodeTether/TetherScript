//! Test value construction and pixel inspection.
use super::*;
pub fn map(fields: Vec<(&str, Value)>) -> Value {
    Value::Map(Rc::new(RefCell::new(
        fields.into_iter().map(|(k, v)| (k.into(), v)).collect(),
    )))
}
pub fn text(s: &str) -> Value {
    Value::Str(Rc::new(s.into()))
}
pub fn bytes(b: &[u8]) -> Value {
    Value::Bytes(Rc::new(RefCell::new(b.to_vec())))
}
pub fn field(v: &Value, k: &str) -> Value {
    let Value::Map(m) = v else { panic!("map") };
    m.borrow().get(k).cloned().unwrap_or(Value::Nil)
}
pub fn set(v: &Value, k: &str, x: Value) {
    let Value::Map(m) = v else { panic!("map") };
    m.borrow_mut().insert(k.into(), x);
}
pub fn element(v: Value, i: usize) -> Value {
    let Value::List(a) = v else { panic!("list") };
    a.borrow()[i].clone()
}
pub fn data(v: &Value, key: &str) -> Vec<u8> {
    let Value::Bytes(b) = field(v, key) else {
        panic!("bytes")
    };
    b.borrow().clone()
}
pub fn pixel(image: &Value, x: usize, y: usize) -> [u8; 4] {
    data(image, "rgba")[(y * 64 + x) * 4..(y * 64 + x) * 4 + 4]
        .try_into()
        .unwrap()
}
