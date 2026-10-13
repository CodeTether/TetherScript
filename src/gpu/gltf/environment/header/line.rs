//! Bounded text header lines; binary pixel data is never decoded as text.
pub(super) fn line<'a>(bytes: &'a [u8], offset: &mut usize) -> Result<&'a str, String> {
    let start = *offset;
    let length = bytes
        .get(start..)
        .and_then(|s| s.iter().position(|b| *b == b'\n'))
        .ok_or("gltf: truncated HDR header")?;
    *offset = start + length + 1;
    if *offset > 65536 {
        return Err("gltf: HDR header exceeds 64 KiB".into());
    }
    std::str::from_utf8(&bytes[start..start + length])
        .map(|s| s.trim_end_matches('\r'))
        .map_err(|_| "gltf: HDR header is not UTF-8".into())
}
