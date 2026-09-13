//! views regression coverage.
use super::*;
#[test]
fn buffer_view_images_are_checked_before_reading() {
    let model = model();
    let image = image_descriptor(&model);
    set(&image, "uri", Value::Nil);
    set(&image, "bufferView", Value::Int(900));
    set(&image, "mimeType", text("image/png"));
    assert!(render(&model, &options(&[]), 1024)
        .unwrap_err()
        .contains("out of range"));
}
