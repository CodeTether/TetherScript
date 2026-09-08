//! Resolve embedded data or caller-supplied buffers; never follow paths/URLs.
use super::json::*;
use crate::value::Value;
mod resolve;
use resolve::resolve;
pub(super) fn load(
    root: &Value,
    mut bin: Option<Vec<u8>>,
    options: &Value,
) -> Result<Vec<Vec<u8>>, String> {
    let mut out = vec![];
    let mut total = 0usize;
    let buffers = list(&field(root, "buffers"), "buffers")?;
    if buffers.len() > 256 {
        return Err("gltf: buffer count exceeds 256".into());
    }
    for (i, b) in buffers.iter().enumerate() {
        let size = index(&field(b, "byteLength"), "buffer.byteLength")?;
        if size > 16 * 1024 * 1024 {
            return Err("gltf: buffer exceeds 16 MiB".into());
        }
        total = total
            .checked_add(size)
            .ok_or("gltf: buffer size overflow")?;
        if total > 32 * 1024 * 1024 {
            return Err("gltf: combined buffers exceed 32 MiB".into());
        }
        let mut bytes = if let Some(uri) = text(&field(b, "uri")) {
            resolve(&uri, options, size)?
        } else if i == 0 {
            bin.take().ok_or("gltf: missing GLB BIN buffer")?
        } else {
            return Err("gltf: only buffer 0 may use GLB BIN".into());
        };
        if bytes.len() < size {
            return Err(format!("gltf: buffer {i} shorter than byteLength"));
        }
        bytes.truncate(size);
        out.push(bytes);
    }
    Ok(out)
}
