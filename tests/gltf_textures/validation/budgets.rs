//! budgets regression coverage.
use super::*;
#[test]
fn texture_grants_include_mip_memory_and_can_be_disabled() {
    let model = model();
    let options = options(include_bytes!("../budget.png"));
    assert!(render(&model, &options, 0).unwrap_err().contains("texture"));
    sampler(&model, "minFilter", 9987);
    assert!(render(&model, &options, 64)
        .unwrap_err()
        .contains("texture"));
    // 4x4 RGBA is 64 bytes, but its 2x2 and 1x1 mips also count.
}
