//! The GPU capability uses normal language attenuation and revocation checks.
use super::GpuAuthority;
use crate::{
    capability::Authority,
    value::{Runtime, Value},
};
use std::{any::Any, rc::Rc};

impl Authority for GpuAuthority {
    fn narrow(&self, params: &Value) -> Result<Rc<dyn Authority>, String> {
        super::narrow::grant(self, params).map(|grant| Rc::new(grant) as Rc<dyn Authority>)
    }

    fn invoke(
        &self,
        _runtime: &mut dyn Runtime,
        method: &str,
        args: &[Value],
    ) -> Result<Value, String> {
        super::dispatch::invoke(self, method, args)
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

// No raw device handles, pointers, shaders, or unchecked memory are exposed.
// Vulkan operations are synchronous; the payload bound is not a wall-time
// deadline or a promise that the operating system's GPU driver cannot block.
