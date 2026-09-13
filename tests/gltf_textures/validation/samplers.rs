//! samplers regression coverage.
use super::*;
#[test]
fn invalid_uv_and_sampler_values_are_named() {
    let model = model();
    let options = options(include_bytes!("../quadrants.png"));
    sampler(&model, "wrapT", 123);
    assert!(render(&model, &options, 1024).unwrap_err().contains("wrap"));
    sampler(&model, "wrapT", 33071);
    sampler(&model, "magFilter", 123);
    assert!(render(&model, &options, 1024)
        .unwrap_err()
        .contains("magFilter"));
    sampler(&model, "magFilter", 9728);
    let pbr = field(
        &element(field(&model, "materials"), 0),
        "pbrMetallicRoughness",
    );
    set(&field(&pbr, "baseColorTexture"), "texCoord", Value::Int(1));
    assert!(render(&model, &options, 1024)
        .unwrap_err()
        .contains("TEXCOORD_0"));
}
