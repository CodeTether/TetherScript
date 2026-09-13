//! png_uri regression coverage.
use super::*;
#[test]
#[ignore = "requires real Vulkan GPU"]
fn png_data_uri_and_external_image_match() {
    let model = model();
    let options = options(include_bytes!("../quadrants.png"));
    let external = render(&model, &options, 1024).unwrap();
    let encoded = encode_base64(include_bytes!("../quadrants.png"));
    set(
        &image_descriptor(&model),
        "uri",
        text(&format!("data:image/png;base64,{encoded}")),
    );
    set(&options, "images", Value::Nil);
    let embedded = render(&model, &options, 1024).unwrap();
    assert_eq!(data(&external, "rgba"), data(&embedded, "rgba"));
}
