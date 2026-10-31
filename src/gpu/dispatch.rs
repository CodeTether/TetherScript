//! Script method dispatch is small and validates arguments before Vulkan calls.
use super::GpuAuthority;
use crate::value::Value;
use std::{cell::RefCell, rc::Rc};

pub(super) fn invoke(
    authority: &GpuAuthority,
    method: &str,
    args: &[Value],
) -> Result<Value, String> {
    match method {
        "info" if args.is_empty() => super::info::get(authority),
        "info" => Err("gpu.info: expected no arguments".into()),
        "render_gltf" => super::render::invoke(authority, args),
        "vector_add" => super::compute::invoke(authority, args),
        "fill" => {
            let (count, word) = super::params::fill(args, authority.max_words)?;
            let bytes = super::fill::run(authority.device, count, word)?;
            Ok(Value::Bytes(Rc::new(RefCell::new(bytes))))
        }
        _ => Err(format!(
            "gpu: unknown method `{method}` (supported: info, fill, vector_add, render_gltf)"
        )),
    }
}
