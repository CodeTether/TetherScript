//! png decoder test.
use super::*;
#[test]
fn png_palette_and_gray_alpha_expand_without_color_conversion() {
    let (palette, _) = decode::image(
        include_bytes!("../../../../../tests/gltf_textures/palette.png"),
        Some("image/png"),
        Sampler::white(),
        1024,
    )
    .unwrap();
    assert_eq!(palette.pixels, vec![255, 0, 0, 255, 0, 255, 0, 255]);
    let (gray, _) = decode::image(
        include_bytes!("../../../../../tests/gltf_textures/gray-alpha.png"),
        None,
        Sampler::white(),
        1024,
    )
    .unwrap();
    assert_eq!(gray.pixels, vec![128, 128, 128, 64]);
}
