//! A child GPU grant may reduce payload bounds, never change its adapter.
use super::{params, GpuAuthority};
use crate::value::Value;
mod environment;

pub(super) fn grant(parent: &GpuAuthority, params: &Value) -> Result<GpuAuthority, String> {
    let Value::Map(fields) = params else {
        return Err("gpu.narrow: expected a map with max_words".into());
    };
    let fields = fields.borrow();
    for name in fields.keys() {
        if name != "max_words" && name != "max_texture_bytes" && name != "max_environment_bytes" {
            return Err(format!(
                "gpu.narrow: unsupported field `{name}`; device access cannot expand"
            ));
        }
    }
    let mut limit = parent.max_words;
    if let Some(value) = fields.get("max_words") {
        let value = params::integer(value, "gpu.narrow max_words")?;
        limit = usize::try_from(value).map_err(|_| "gpu.narrow: max_words must be non-negative")?;
        if limit > parent.max_words {
            return Err("gpu.narrow: max_words cannot exceed the parent grant".into());
        }
    }
    let mut texture_limit = parent.max_texture_bytes;
    if let Some(value) = fields.get("max_texture_bytes") {
        let n = params::integer(value, "gpu.narrow max_texture_bytes")?;
        texture_limit =
            usize::try_from(n).map_err(|_| "gpu.narrow: texture limit must be non-negative")?;
        if texture_limit > parent.max_texture_bytes {
            return Err("gpu.narrow: texture limit cannot exceed parent grant".into());
        }
    }
    let environment_limit = environment::limit(parent, &fields)?;
    Ok(GpuAuthority {
        device: parent.device,
        max_words: limit,
        max_texture_bytes: texture_limit,
        max_environment_bytes: environment_limit,
    })
}
