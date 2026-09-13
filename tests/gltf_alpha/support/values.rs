//! Value and readback helpers.
use super::*;
pub fn text(v: &str) -> Value {
    Value::Str(Rc::new(v.into()))
}
pub fn bytes(v: &[u8]) -> Value {
    Value::Bytes(Rc::new(RefCell::new(v.to_vec())))
}
pub fn json(v: &str) -> Value {
    tetherscript::json::parse(&text(v)).unwrap()
}
pub fn map(pairs: Vec<(&str, Value)>) -> Value {
    Value::Map(Rc::new(RefCell::new(
        pairs.into_iter().map(|(k, v)| (k.into(), v)).collect(),
    )))
}
pub fn field(v: &Value, key: &str) -> Value {
    let Value::Map(m) = v else { panic!("map") };
    m.borrow().get(key).cloned().unwrap_or(Value::Nil)
}
pub fn set(v: &Value, key: &str, value: Value) {
    let Value::Map(m) = v else { panic!("map") };
    m.borrow_mut().insert(key.into(), value);
}
pub fn item(v: Value, i: usize) -> Value {
    let Value::List(a) = v else { panic!("list") };
    a.borrow()[i].clone()
}
pub fn data(v: &Value, key: &str) -> Vec<u8> {
    let Value::Bytes(b) = field(v, key) else {
        panic!("bytes")
    };
    b.borrow().clone()
}
pub fn pixel(v: &Value, x: usize, y: usize) -> [u8; 4] {
    data(v, "rgba")[(y * 64 + x) * 4..(y * 64 + x) * 4 + 4]
        .try_into()
        .unwrap()
}
pub fn number(v: f64) -> Value {
    Value::Float(v)
}
