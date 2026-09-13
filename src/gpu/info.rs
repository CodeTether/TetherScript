//! Adapter metadata comes from Vulkan, never from shell commands or fake devices.
use super::{context::Context, GpuAuthority};
use crate::value::Value;
use ash::vk;
use std::{cell::RefCell, collections::HashMap, ffi::CStr, rc::Rc};

pub(super) fn get(authority: &GpuAuthority) -> Result<Value, String> {
    let context = Context::open(authority.device)?;
    let properties = context.properties;
    // Vulkan specifies a nul-terminated deviceName in VkPhysicalDeviceProperties.
    let name = unsafe { CStr::from_ptr(properties.device_name.as_ptr()) }.to_string_lossy();
    let version = properties.api_version;
    let fields = [
        ("backend", text("vulkan")),
        ("name", text(&name)),
        ("hardware", Value::Bool(true)),
        ("index", Value::Int(authority.device as i64)),
        ("vendor_id", Value::Int(properties.vendor_id as i64)),
        ("device_id", Value::Int(properties.device_id as i64)),
        (
            "driver_version_raw",
            Value::Int(properties.driver_version as i64),
        ),
        (
            "api_version",
            text(&format!(
                "{}.{}.{}",
                vk::api_version_major(version),
                vk::api_version_minor(version),
                vk::api_version_patch(version)
            )),
        ),
        (
            "max_texture_bytes",
            Value::Int(authority.max_texture_bytes as i64),
        ),
        (
            "max_fill_bytes",
            Value::Int((authority.max_words * 4) as i64),
        ),
    ];
    Ok(Value::Map(Rc::new(RefCell::new(
        fields
            .into_iter()
            .map(|(k, v)| (k.into(), v))
            .collect::<HashMap<_, _>>(),
    ))))
}

fn text(value: &str) -> Value {
    Value::Str(Rc::new(value.into()))
}
