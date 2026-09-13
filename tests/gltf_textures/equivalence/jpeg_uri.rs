//! jpeg_uri regression coverage.
use super::*;
#[test]
#[ignore = "requires real Vulkan GPU"]
fn jpeg_data_uri_and_external_image_match() {
    let model = model();
    let options = options(include_bytes!("../gray.jpg"));
    let external = render(&model, &options, 1024).unwrap();
    let encoded = encode_base64(include_bytes!("../gray.jpg"));
    set(
        &image_descriptor(&model),
        "uri",
        text(&format!("data:image/jpeg;base64,{encoded}")),
    );
    set(&options, "images", Value::Nil);
    assert_eq!(
        data(&external, "rgba"),
        data(&render(&model, &options, 1024).unwrap(), "rgba")
    );
}
