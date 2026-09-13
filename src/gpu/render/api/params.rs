//! Render dimensions and option names are checked before loading assets/drivers.
use crate::{gpu::GpuAuthority, value::Value};
pub(super) fn dimensions(
    authority: &GpuAuthority,
    options: &Value,
) -> Result<(usize, usize), String> {
    let Value::Map(fields) = options else {
        return Err("gpu.render_gltf: options must be a map".into());
    };
    let fields = fields.borrow();
    for key in fields.keys() {
        if ![
            "width", "height", "buffers", "images", "eye", "target", "up", "fov", "unlit",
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
    let dimension = |name| -> Result<usize, String> {
        match fields.get(name) {
            None => Ok(256),
            Some(v) => usize::try_from(crate::gpu::params::integer(v, name)?)
                .map_err(|_| format!("gpu.render_gltf: {name} must be positive")),
        }
    };
    let (width, height) = (dimension("width")?, dimension("height")?);
    let pixels = width
        .checked_mul(height)
        .ok_or("gpu.render_gltf: dimensions overflow")?;
    if width == 0 || height == 0 || width > 2048 || height > 2048 || pixels > authority.max_words {
        return Err(format!(
            "gpu.render_gltf: image exceeds grant limit of {} pixels or invalid dimensions",
            authority.max_words
        ));
    }
    Ok((width, height))
}
