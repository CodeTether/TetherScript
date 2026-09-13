//! wrap regression coverage.
use super::*;
#[test]
#[ignore = "requires real Vulkan GPU"]
fn sampler_wrap_modes_are_distinct_and_correct() {
    for (wrap, coords, expected) in [
        (10497, [1.25, -0.25], [0, 0, 255, 255]),
        (33071, [1.25, -0.25], [0, 255, 0, 255]),
        (33648, [1.25, -0.25], [0, 255, 0, 255]),
        (33648, [-0.25, 1.25], [0, 0, 255, 255]),
    ] {
        let model = model();
        uv(&model, &[coords; 4], false);
        sampler(&model, "wrapS", wrap);
        sampler(&model, "wrapT", wrap);
        let image = render(&model, &options(include_bytes!("../quadrants.png")), BUDGET).unwrap();
        assert_eq!(
            pixel(&image, 32, 32),
            expected,
            "wrap={wrap}, uv={coords:?}"
        );
    }
}
