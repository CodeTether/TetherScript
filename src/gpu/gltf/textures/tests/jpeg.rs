//! jpeg decoder test.
use super::*;
#[test]
fn jpeg_rgb_and_grayscale_are_rgba8() {
    for bytes in [
        include_bytes!("../../../../../tests/gltf_textures/gray.jpg").as_slice(),
        include_bytes!("../../../../../tests/gltf_textures/gray-luma.jpg"),
    ] {
        let (image, _) = decode::image(bytes, Some("image/jpeg"), Sampler::white(), 1024).unwrap();
        assert_eq!((image.width, image.height, image.pixels.len()), (8, 8, 256));
        assert!(image
            .pixels
            .chunks_exact(4)
            .all(|p| p == [128, 128, 128, 255]));
    }
}
