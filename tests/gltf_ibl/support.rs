//! Public capability invocation and in-memory, independently encoded fixtures.
use std::{cell::RefCell, rc::Rc};
pub use tetherscript::value::Value;
use tetherscript::{capability::Authority, gpu::GpuAuthority, value::Runtime};
#[path = "support/model.rs"]
mod model;
pub use model::*;
#[path = "support/hdr.rs"]
mod hdr;
pub use hdr::*;
struct NoCalls;
impl Runtime for NoCalls {
    fn invoke(&mut self, _: &Value, _: &[Value]) -> Result<Value, String> {
        Err("unexpected callback".into())
    }
}
pub fn text(s: &str) -> Value {
    Value::Str(Rc::new(s.into()))
}
pub fn bytes(b: &[u8]) -> Value {
    Value::Bytes(Rc::new(RefCell::new(b.to_vec())))
}
pub fn json(s: &str) -> Value {
    tetherscript::json::parse(&text(s)).unwrap()
}
pub fn field(v: &Value, k: &str) -> Value {
    let Value::Map(m) = v else { panic!("map") };
    m.borrow().get(k).cloned().unwrap_or(Value::Nil)
}
pub fn set(v: &Value, k: &str, x: Value) {
    let Value::Map(m) = v else { panic!("map") };
    m.borrow_mut().insert(k.into(), x);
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
pub fn call(model: &Value, opts: &Value, budget: usize) -> Result<Value, String> {
    let gpu = GpuAuthority::new(0)
        .narrow(&json(&format!("{{\"max_environment_bytes\":{budget}}}")))
        .unwrap();
    gpu.invoke(
        &mut NoCalls,
        "render_gltf",
        &[tetherscript::json::encode(model).unwrap(), opts.clone()],
    )
}
