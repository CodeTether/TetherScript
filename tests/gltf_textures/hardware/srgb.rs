//! srgb regression coverage.
use super::*;
#[test]
#[ignore = "requires real Vulkan GPU"]
fn srgb_sampling_is_not_double_decoded_and_factor_is_linear() {
    for image in [
        include_bytes!("../gray.png").as_slice(),
        include_bytes!("../gray.jpg"),
        include_bytes!("../gray-luma.jpg"),
    ] {
        let model = model();
        let options = options(image);
        let full = render(&model, &options, BUDGET).unwrap();
        assert!((i32::from(pixel(&full, 32, 32)[0]) - 128).abs() <= 2);
        factor(&model, "[0.5,0.5,0.5,1]");
        let half = render(&model, &options, BUDGET).unwrap();
        assert!((i32::from(pixel(&half, 32, 32)[0]) - 92).abs() <= 2);
    }
}
