//! Repeated rendering must not unload/reinitialize the driver between calls.
use super::*;

#[test]
#[ignore = "requires real Vulkan GPU"]
fn repeated_rendering_keeps_hardware_available() {
    let model = model();
    let options = options(include_bytes!("../gray.png"));
    for iteration in 0..32 {
        let image =
            render(&model, &options, 1024).unwrap_or_else(|e| panic!("iteration {iteration}: {e}"));
        assert!((i32::from(pixel(&image, 32, 32)[0]) - 128).abs() <= 2);
    }
}
