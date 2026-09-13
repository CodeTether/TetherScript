//! mips decoder test.
use super::*;
#[test]
fn complete_mip_storage_is_charged_before_decoding() {
    let sampler = Sampler::parse(&Value::Nil).unwrap();
    let (image, cost) = decode::image(
        include_bytes!("../../../../../tests/gltf_textures/checker.png"),
        None,
        sampler,
        340,
    )
    .unwrap();
    assert_eq!((image.levels, cost), (4, 340));
    assert!(decode::image(
        include_bytes!("../../../../../tests/gltf_textures/checker.png"),
        None,
        Sampler::parse(&Value::Nil).unwrap(),
        339
    )
    .is_err());
}
