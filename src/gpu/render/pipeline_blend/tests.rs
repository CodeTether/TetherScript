//! Verify depth writes are disabled only for BLEND and alpha factors are straight.
use super::*;
#[test]
fn depth_and_blend_state_matches_coverage_contract() {
    let solid = super::super::pipeline_state::depth(false);
    let blended = super::super::pipeline_state::depth(true);
    assert_eq!(solid.depth_test_enable, vk::TRUE);
    assert_eq!(solid.depth_write_enable, vk::TRUE);
    assert_eq!(blended.depth_test_enable, vk::TRUE);
    assert_eq!(blended.depth_write_enable, vk::FALSE);
    let state = attachment(true);
    assert_eq!(state.blend_enable, vk::TRUE);
    assert!(state.src_color_blend_factor == vk::BlendFactor::SRC_ALPHA);
    assert!(state.dst_color_blend_factor == vk::BlendFactor::ONE_MINUS_SRC_ALPHA);
    assert!(state.src_alpha_blend_factor == vk::BlendFactor::ONE);
    assert_eq!(attachment(false).blend_enable, vk::FALSE);
}
