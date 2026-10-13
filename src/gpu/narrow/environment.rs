//! Independently attenuate HDR/precomputed-map storage, never expand authority.
use super::*;
use std::collections::HashMap;
pub(super) fn limit(
    parent: &GpuAuthority,
    fields: &HashMap<String, Value>,
) -> Result<usize, String> {
    let Some(value) = fields.get("max_environment_bytes") else {
        return Ok(parent.max_environment_bytes);
    };
    let n = params::integer(value, "gpu.narrow max_environment_bytes")?;
    let n = usize::try_from(n).map_err(|_| "gpu.narrow: environment limit must be non-negative")?;
    if n > parent.max_environment_bytes {
        return Err("gpu.narrow: environment limit cannot exceed parent grant".into());
    }
    Ok(n)
}
