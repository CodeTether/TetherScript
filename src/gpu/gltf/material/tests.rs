//! Core glTF defaults and explicit material errors need no GPU.
use super::*;

#[test]
fn missing_material_uses_core_metallic_roughness_defaults() {
    let m = parse::material(&Value::Nil).unwrap();
    assert_eq!(m.base, [1.; 4]);
    assert_eq!(m.alpha, Alpha::Opaque);
    assert_eq!(m.alpha_cutoff, 0.5);
    assert_eq!((m.metallic, m.roughness), (1., 1.));
    assert_eq!(m.emissive, [0.; 3]);
    assert_eq!(m.textures, [None; 5]);
    assert!(!m.double_sided);
}

#[test]
fn all_five_texture_channels_and_factors_are_recorded() {
    let value=crate::json::parse_str(r#"{"pbrMetallicRoughness":{"baseColorTexture":{"index":1},"metallicRoughnessTexture":{"index":2}},"normalTexture":{"index":3,"scale":0.5},"occlusionTexture":{"index":4,"strength":0.25},"emissiveTexture":{"index":5},"emissiveFactor":[1,0,0],"doubleSided":true}"#).unwrap();
    let m = parse::material(&value).unwrap();
    assert_eq!(m.textures, [Some(1), Some(2), Some(3), Some(4), Some(5)]);
    assert_eq!((m.normal_scale, m.occlusion), (0.5, 0.25));
    assert!(m.double_sided);
}

#[test]
fn malformed_flags_and_unsupported_modes_are_named() {
    for source in [
        r#"{"doubleSided":1}"#,
        r#"{"alphaMode":"ADDITIVE"}"#,
        r#"{"pbrMetallicRoughness":{"metallicFactor":2}}"#,
    ] {
        assert!(parse::material(&crate::json::parse_str(source).unwrap()).is_err());
    }
}
