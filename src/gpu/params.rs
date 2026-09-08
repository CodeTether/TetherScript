//! Validate script-supplied transfer dimensions before any driver access.
use crate::value::Value;

pub(super) fn fill(args: &[Value], maximum: usize) -> Result<(usize, u32), String> {
    let [count, word] = args else {
        return Err("gpu.fill: expected word_count and u32 pattern".into());
    };
    let count = integer(count, "gpu.fill word_count")?;
    let word = integer(word, "gpu.fill pattern")?;
    let count = usize::try_from(count).map_err(|_| "gpu.fill: word_count must be non-negative")?;
    if count > maximum {
        return Err(format!(
            "gpu.fill: word_count {count} exceeds grant limit {maximum}"
        ));
    }
    let word = u32::try_from(word).map_err(|_| "gpu.fill: pattern must be in 0..=4294967295")?;
    Ok((count, word))
}

pub(super) fn integer(value: &Value, parameter: &str) -> Result<i64, String> {
    match value {
        Value::Int(value) => Ok(*value),
        value => Err(format!(
            "{parameter}: expected int, got {}",
            value.type_name()
        )),
    }
}
