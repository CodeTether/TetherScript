//! Bounded fixed-kernel numeric operations; no script-provided shader code.
//!
//! `invoke` validates lists before opening a device, then returns f32 results
//! widened to language floats. Empty vectors never access the driver.
use super::GpuAuthority;
use crate::value::Value;
use std::{cell::RefCell, rc::Rc};
mod decode;
mod kernel;
mod params;
mod run;
#[cfg(test)]
mod tests;

pub(super) fn invoke(authority: &GpuAuthority, args: &[Value]) -> Result<Value, String> {
    let (count, bytes) = params::encode(args, authority.max_words)?;
    if count == 0 {
        return Ok(Value::List(Rc::new(RefCell::new(Vec::new()))));
    }
    let bytes = run::add(authority.device, count, &bytes)?;
    let values = decode::values(&bytes)?;
    Ok(Value::List(Rc::new(RefCell::new(values))))
}
