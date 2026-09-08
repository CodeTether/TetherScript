//! Accessor stride, alignment and count validation.
use super::*;
pub(super) fn range(
    a: &Value,
    view: &Value,
    unit: usize,
    width: usize,
) -> Result<(usize, usize, usize, usize), String> {
    let stride = optional(view, "byteStride", width)?;
    let offset = optional(a, "byteOffset", 0)?;
    let count = index(&field(a, "count"), "accessor.count")?;
    let absolute = optional(view, "byteOffset", 0)?
        .checked_add(offset)
        .ok_or("gltf: accessor alignment overflow")?;
    if count > 1_000_000 || stride < width || stride % unit != 0 || absolute % unit != 0 {
        return Err("gltf: invalid accessor count/stride/alignment".into());
    }
    if !matches!(field(view, "byteStride"), Value::Nil)
        && (!(4..=252).contains(&stride) || stride % 4 != 0)
    {
        return Err("gltf: byteStride must be a multiple of 4 in 4..=252".into());
    }
    let end = if count == 0 {
        offset
    } else {
        offset
            .checked_add(
                (count - 1)
                    .checked_mul(stride)
                    .ok_or("gltf: accessor overflow")?,
            )
            .and_then(|v| v.checked_add(width))
            .ok_or("gltf: accessor overflow")?
    };
    Ok((offset, end, stride, count))
}
