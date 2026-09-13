//! Pixel and full mip-chain budgets are checked before codec allocation.
use super::*;
pub(super) fn check(
    width: u32,
    height: u32,
    mip: Mip,
    budget: usize,
) -> Result<(u32, usize), String> {
    if width == 0 || height == 0 || width > 4096 || height > 4096 {
        return Err("gltf: texture dimensions must be in 1..=4096".into());
    }
    let (mut w, mut h, mut count, mut bytes) = (width as usize, height as usize, 0, 0usize);
    loop {
        bytes = bytes
            .checked_add(w * h * 4)
            .ok_or("gltf: texture allocation overflow")?;
        count += 1;
        if (w == 1 && h == 1) || mip == Mip::None {
            break;
        }
        w = (w / 2).max(1);
        h = (h / 2).max(1);
    }
    if bytes > budget {
        return Err(format!("gltf: decoded texture/mips need {bytes} bytes, exceeding remaining texture grant {budget}"));
    }
    Ok((count, bytes))
}
