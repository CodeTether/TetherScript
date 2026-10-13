//! Accepted render settings; numeric light values are checked before device access.
use crate::value::Value;
use std::collections::HashMap;
pub(super) fn validate(fields: &HashMap<String, Value>) -> Result<(), String> {
    for key in fields.keys() {
        if ![
            "width",
            "height",
            "buffers",
            "images",
            "eye",
            "target",
            "up",
            "fov",
            "unlit",
            "light_direction",
            "light_color",
            "light_intensity",
            "ambient",
            "exposure",
            "environment",
            "environment_intensity",
            "environment_rotation",
        ]
        .contains(&key.as_str())
        {
            return Err(format!("gpu.render_gltf: unknown option {key}"));
        }
    }
    if fields
        .get("unlit")
        .is_some_and(|v| !matches!(v, Value::Bool(_)))
    {
        return Err("gpu.render_gltf: unlit must be boolean".into());
    }
    Ok(())
}
