//! images regression coverage.
use super::*;
#[test]
fn corrupt_mime_and_oversized_images_are_rejected() {
    let model = model();
    assert!(render(&model, &options(b"not an image"), 1024)
        .unwrap_err()
        .contains("encoding"));
    assert!(render(
        &model,
        &options(include_bytes!("../oversized.png")),
        16 * 1024 * 1024
    )
    .unwrap_err()
    .contains("dimensions"));
    let png = include_bytes!("../quadrants.png");
    assert!(render(&model, &options(&png[..40]), 1024)
        .unwrap_err()
        .contains("PNG"));
    set(&image_descriptor(&model), "mimeType", text("image/jpeg"));
    assert!(render(&model, &options(png), 1024)
        .unwrap_err()
        .contains("MIME"));
}
