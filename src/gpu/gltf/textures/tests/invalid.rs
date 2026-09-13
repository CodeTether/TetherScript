//! invalid decoder test.
use super::*;
#[test]
fn invalid_image_type_and_sampler_flags_are_errors() {
    assert!(decode::image(b"GIF89a", None, Sampler::white(), 1024).is_err());
    let bad = crate::json::parse_str(r#"{"minFilter":7}"#).unwrap();
    assert!(Sampler::parse(&bad).is_err());
}
