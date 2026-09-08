//! Bound JSON nesting before entering the general recursive JSON parser.
pub(super) fn check(source: &str) -> Result<(), String> {
    let (mut depth, mut string, mut escape) = (0usize, false, false);
    for byte in source.bytes() {
        if string {
            if escape {
                escape = false;
            } else if byte == b'\\' {
                escape = true;
            } else if byte == b'"' {
                string = false;
            }
        } else {
            match byte {
                b'"' => string = true,
                b'{' | b'[' => {
                    depth += 1;
                    if depth > 128 {
                        return Err("gltf: JSON nesting exceeds 128".into());
                    }
                }
                b'}' | b']' => depth = depth.saturating_sub(1),
                _ => {}
            }
        }
    }
    Ok(())
}
