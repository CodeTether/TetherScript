//! validation regression case.
use super::*;
#[test]
fn dimensions_and_input_types_are_bounded() {
    for size in [0, -1, 2049, i64::MAX] {
        assert!(call(Value::Nil, options(size))
            .unwrap_err()
            .contains("gpu.render_gltf"));
    }
    assert!(call(Value::Nil, options(64)).unwrap_err().contains("gltf"));
    assert!(call(text("{}"), options(64))
        .unwrap_err()
        .contains("asset.version"));
    assert!(call(bytes(b"glTF"), options(64))
        .unwrap_err()
        .contains("GLB"));
}
