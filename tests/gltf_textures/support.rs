//! Native capability calls and compact fixture helpers.
use std::{cell::RefCell, rc::Rc};
pub use tetherscript::value::Value;
use tetherscript::{capability::Authority, gpu::GpuAuthority, value::Runtime};
#[path = "support/model.rs"]
mod model;
pub use model::*;
struct NoCalls;
impl Runtime for NoCalls {
    fn invoke(&mut self, _: &Value, _: &[Value]) -> Result<Value, String> {
        Err("no callbacks expected".into())
    }
}
pub fn render(model: &Value, options: &Value, budget: usize) -> Result<Value, String> {
    render_data(tetherscript::json::encode(model).unwrap(), options, budget)
}
pub fn render_data(model: Value, options: &Value, budget: usize) -> Result<Value, String> {
    let gpu = GpuAuthority::new(0)
        .narrow(&map(vec![("max_texture_bytes", Value::Int(budget as i64))]))
        .unwrap();
    gpu.invoke(&mut NoCalls, "render_gltf", &[model, options.clone()])
}
#[path = "support/values.rs"]
mod values;
pub use values::*;
#[path = "support/base64.rs"]
mod base64;
use base64::decode_base64;
pub use base64::encode_base64;
#[path = "support/uv.rs"]
mod uv;
pub use uv::uv;
