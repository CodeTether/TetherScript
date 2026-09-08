//! Checked little-endian accessor component decoding and normalization.
pub(super) fn size(kind: usize) -> Result<usize, String> {
    match kind {
        5120 | 5121 => Ok(1),
        5122 | 5123 => Ok(2),
        5125 | 5126 => Ok(4),
        _ => Err(format!("gltf: unsupported componentType {kind}")),
    }
}
pub(super) fn read(bytes: &[u8], kind: usize, normalized: bool) -> Result<f32, String> {
    let value = match kind {
        5126 => f32::from_le_bytes(bytes.try_into().unwrap()),
        5121 => {
            if normalized {
                bytes[0] as f32 / 255.0
            } else {
                bytes[0] as f32
            }
        }
        5123 => {
            let v = u16::from_le_bytes(bytes.try_into().unwrap()) as f32;
            if normalized {
                v / 65535.0
            } else {
                v
            }
        }
        _ => {
            return Err(format!(
                "gltf: componentType {kind} unsupported for this attribute"
            ))
        }
    };
    if value.is_finite() {
        Ok(value)
    } else {
        Err("gltf: accessor contains non-finite values".into())
    }
}
pub(super) fn unsigned(bytes: &[u8], kind: usize) -> Result<usize, String> {
    match kind {
        5121 => Ok(bytes[0] as usize),
        5123 => Ok(u16::from_le_bytes(bytes.try_into().unwrap()) as usize),
        5125 => Ok(u32::from_le_bytes(bytes.try_into().unwrap()) as usize),
        _ => Err("gltf: indices must be unsigned byte/short/int".into()),
    }
}
