//! Report the independent payload limits carried by this GPU authority.
use super::*;
pub(super) fn fields(authority: &GpuAuthority) -> [(&'static str, Value); 3] {
    [
        (
            "max_fill_bytes",
            Value::Int((authority.max_words * 4) as i64),
        ),
        (
            "max_texture_bytes",
            Value::Int(authority.max_texture_bytes as i64),
        ),
        (
            "max_environment_bytes",
            Value::Int(authority.max_environment_bytes as i64),
        ),
    ]
}
