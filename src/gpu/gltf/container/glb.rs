//! GLB v2 chunk framing.
fn word(bytes: &[u8], at: usize) -> Result<u32, String> {
    let raw = bytes.get(at..at + 4).ok_or("gltf: truncated GLB header")?;
    Ok(u32::from_le_bytes(raw.try_into().unwrap()))
}
pub(super) fn glb(bytes: &[u8]) -> Result<(Vec<u8>, Option<Vec<u8>>), String> {
    if word(bytes, 4)? != 2 || word(bytes, 8)? as usize != bytes.len() {
        return Err("gltf: invalid GLB version or length".into());
    }
    let mut offset = 12usize;
    let mut json = None;
    let mut bin = None;
    while offset < bytes.len() {
        let size = word(bytes, offset)? as usize;
        let kind = word(bytes, offset + 4)?;
        let end = offset
            .checked_add(8)
            .and_then(|v| v.checked_add(size))
            .ok_or("gltf: GLB chunk overflow")?;
        if !size.is_multiple_of(4) || end > bytes.len() {
            return Err("gltf: invalid GLB chunk bounds/alignment".into());
        }
        if offset == 12 && kind != 0x4e4f534a {
            return Err("gltf: first GLB chunk must be JSON".into());
        }
        let payload = bytes[offset + 8..end].to_vec();
        match kind {
            0x4e4f534a if json.is_none() => json = Some(payload),
            0x004e4942 if bin.is_none() => bin = Some(payload),
            0x4e4f534a | 0x004e4942 => return Err("gltf: duplicate GLB chunk".into()),
            _ => {}
        }
        offset = end;
    }
    Ok((json.ok_or("gltf: missing GLB JSON")?, bin))
}
