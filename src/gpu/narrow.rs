//! A child GPU grant may reduce payload bounds, never change its adapter.
use super::{params, GpuAuthority};
use crate::value::Value;

pub(super) fn grant(parent: &GpuAuthority, params: &Value) -> Result<GpuAuthority, String> {
    let Value::Map(fields) = params else {
        return Err("gpu.narrow: expected a map with max_words".into());
    };
    let fields = fields.borrow();
    for name in fields.keys() {
        if name != "max_words" {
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
    Ok(GpuAuthority {
        device: parent.device,
        max_words: limit,
    })
}
