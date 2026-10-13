//! HDR decode, bounds and format semantics never need a GPU.
use super::*;
mod fixture;
use fixture::*;
#[test]
fn flat_and_scanline_rle_preserve_linear_hdr_values() {
    let flat = flat(8, [128, 64, 32, 130]);
    let rle = rle(8, [128, 64, 32, 130]);
    let a = load(&options(&flat), 16 * 1024 * 1024).unwrap().unwrap();
    let b = load(&options(&rle), 16 * 1024 * 1024).unwrap().unwrap();
    assert_eq!(a.pixels, b.pixels);
    assert_eq!(a.pixels[0], [2., 1., 0.5, 1.]);
}
#[test]
fn environment_budget_charges_input_and_prepared_maps() {
    let input = options(&flat(1, [128, 128, 128, 129]));
    let cost = prepared_bytes() + 16;
    assert!(load(&input, cost).unwrap().is_some());
    assert!(load(&input, cost - 1).is_err());
    assert!(load(&input, 0).is_err());
}
#[test]
fn malformed_dimensions_and_runs_fail_before_pixel_allocation() {
    let mut bad = rle(8, [128, 128, 128, 129]);
    let at = bad.len() - 8;
    bad[at] = 255;
    assert!(load(&options(&bad), 16 * 1024 * 1024).is_err());
    for header in [
        "#?RADIANCE\nFORMAT=32-bit_rle_rgbe\n\n-Y 2 +X 999999\n",
        "#?RADIANCE\nFORMAT=32-bit_rle_xyze\n\n-Y 1 +X 1\n",
    ] {
        assert!(load(&options(header.as_bytes()), 16 * 1024 * 1024).is_err());
    }
}
#[test]
fn flat_blue_pixels_do_not_masquerade_as_rle_headers() {
    let data = flat(8, [2, 2, 128, 129]);
    let decoded = load(&options(&data), 16 * 1024 * 1024).unwrap().unwrap();
    assert_eq!(decoded.pixels[0], [0.015625, 0.015625, 1., 1.]);
}
