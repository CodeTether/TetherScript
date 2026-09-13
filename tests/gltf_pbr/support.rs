//! Public capability calls and deterministic material fixtures; no GPU mocks.
use std::{cell::RefCell, rc::Rc};
pub use tetherscript::value::Value;
use tetherscript::{capability::Authority, gpu::GpuAuthority, value::Runtime};
#[path = "support/model.rs"]
mod model;
pub use model::*;
struct NoCalls;
impl Runtime for NoCalls {
    fn invoke(&mut self, _: &Value, _: &[Value]) -> Result<Value, String> {
        Err("unexpected callback".into())
    }
}
pub fn call(model: &Value, opts: &Value) -> Result<Value, String> {
    GpuAuthority::new(0).invoke(
        &mut NoCalls,
        "render_gltf",
        &[tetherscript::json::encode(model).unwrap(), opts.clone()],
    )
}
#[path = "support/values.rs"]
mod values;
pub use values::*;
#[path = "support/images.rs"]
mod images;
pub use images::*;
#[path = "support/normals.rs"]
mod normals;
pub use normals::*;

#[path = "support/stream.rs"]
mod stream;
pub use stream::stream;
