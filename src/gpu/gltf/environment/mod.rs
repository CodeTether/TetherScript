//! Explicit, bounded Radiance HDR environment input; no URI or path resolution.
mod header;
mod pixels;
mod rgbe;
use super::json::*;
use crate::value::Value;
mod limits;
pub(in crate::gpu) use limits::*;
pub(in crate::gpu) struct Environment {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<[f32; 4]>,
    pub allocation_limit: u64,
}
pub(in crate::gpu) fn load(options: &Value, budget: usize) -> Result<Option<Environment>, String> {
    let value = field(options, "environment");
    if matches!(value, Value::Nil) {
        return Ok(None);
    }
    if budget == 0 {
        return Err("gltf: environment grant is disabled".into());
    }
    let bytes = match value {
        Value::Bytes(b) if b.borrow().len() <= 16 * 1024 * 1024 => b.borrow().clone(),
        Value::Str(s) if s.len() <= 16 * 1024 * 1024 => s.as_bytes().to_vec(),
        _ => return Err("gltf: environment must be supplied HDR bytes, at most 16 MiB".into()),
    };
    let (width, height, offset) = header::read(&bytes)?;
    let cost = width as usize * height as usize * 16 + prepared_bytes();
    if cost > budget {
        return Err(format!(
            "gltf: environment and prepared maps need {cost} bytes, exceeding grant {budget}"
        ));
    }
    let pixels = pixels::decode(&bytes[offset..], width as usize, height as usize)?;
    Ok(Some(Environment {
        width,
        height,
        pixels,
        allocation_limit: budget as u64 * 2 + 1024 * 1024,
    }))
}

#[cfg(test)]
mod tests;
