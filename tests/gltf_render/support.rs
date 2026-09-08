//! Test values use the public capability API, with no implicit filesystem access.
use std::{cell::RefCell, rc::Rc};
use tetherscript::{
    capability::Authority,
    gpu::GpuAuthority,
    value::{Runtime, Value},
};
struct NoCalls;
impl Runtime for NoCalls {
    fn invoke(&mut self, _: &Value, _: &[Value]) -> Result<Value, String> {
        Err("renderer must not invoke script callbacks".into())
    }
}
pub fn call(data: Value, options: Value) -> Result<Value, String> {
    GpuAuthority::new(0).invoke(&mut NoCalls, "render_gltf", &[data, options])
}
#[path = "support/scene.rs"]
mod scene;
#[path = "support/values.rs"]
mod values;
pub use scene::*;
pub use values::*;
