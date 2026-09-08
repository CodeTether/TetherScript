//! Optional accessor lookup for primitive attributes.
use super::*;
pub(super) fn optional_accessor<'a>(
    asset: &'a Asset,
    v: Value,
    label: &str,
) -> Result<Option<Accessor<'a>>, String> {
    if matches!(v, Value::Nil) {
        Ok(None)
    } else {
        Accessor::new(asset, index(&v, label)?).map(Some)
    }
}
