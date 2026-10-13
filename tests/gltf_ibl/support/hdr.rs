//! Simple flat RGBE fixtures using exact power-of-two radiances.
pub fn constant(pixel: [u8; 4]) -> Vec<u8> {
    let mut out = b"#?RADIANCE\nFORMAT=32-bit_rle_rgbe\n\n-Y 1 +X 1\n".to_vec();
    out.extend_from_slice(&pixel);
    out
}
pub fn hemispheres() -> Vec<u8> {
    let mut out = b"#?RADIANCE\nFORMAT=32-bit_rle_rgbe\n\n-Y 32 +X 64\n".to_vec();
    for _ in 0..32 {
        for x in 0..64 {
            out.extend_from_slice(if x >= 32 {
                &[128, 0, 0, 129]
            } else {
                &[0, 0, 128, 129]
            });
        }
    }
    out
}
pub fn bright_patch() -> Vec<u8> {
    let mut out = b"#?RADIANCE\nFORMAT=32-bit_rle_rgbe\n\n-Y 32 +X 64\n".to_vec();
    for y in 0..32 {
        for x in 0..64 {
            out.extend_from_slice(if (44..52).contains(&x) && (13..19).contains(&y) {
                &[128, 128, 128, 132]
            } else {
                &[0, 0, 0, 0]
            });
        }
    }
    out
}
