//! Test values and readback pixels.
use super::*;
pub fn text(s: &str) -> Value {
    Value::Str(Rc::new(s.into()))
}
pub fn bytes(b: &[u8]) -> Value {
    Value::Bytes(Rc::new(RefCell::new(b.to_vec())))
}
pub fn json(s: &str) -> Value {
    tetherscript::json::parse(&text(s)).unwrap()
}
pub fn map(fields: Vec<(&str, Value)>) -> Value {
    Value::Map(Rc::new(RefCell::new(
        fields.into_iter().map(|(k, v)| (k.into(), v)).collect(),
    )))
}
pub fn field(v: &Value, k: &str) -> Value {
    let Value::Map(m) = v else { panic!("map") };
    m.borrow().get(k).cloned().unwrap_or(Value::Nil)
}
pub fn set(v: &Value, k: &str, value: Value) {
    let Value::Map(m) = v else { panic!("map") };
    m.borrow_mut().insert(k.into(), value);
}
pub fn first(v: Value) -> Value {
    let Value::List(a) = v else { panic!("list") };
    a.borrow()[0].clone()
}
pub fn data(v: &Value, key: &str) -> Vec<u8> {
    let Value::Bytes(b) = field(v, key) else {
        panic!("bytes")
    };
    b.borrow().clone()
}
pub fn pixel(v: &Value) -> [u8; 4] {
    data(v, "rgba")[(32 * 64 + 32) * 4..(32 * 64 + 32) * 4 + 4]
        .try_into()
        .unwrap()
}
pub fn number(n: f64) -> Value {
    Value::Float(n)
}
