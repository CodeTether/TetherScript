//! Normal transforms remain CPU-testable without a Vulkan device.
use super::*;
#[test]
fn inverse_transpose_is_not_the_position_transform() {
    let mut m = matrix::IDENTITY;
    m[0] = 2.;
    m[5] = 3.;
    m[10] = 4.;
    let transform = Transform::new(m).unwrap();
    let actual = transform.normal([1., 1., 1.]).unwrap();
    let expected = normalize([0.5, 1. / 3., 0.25]).unwrap();
    for (a, b) in actual.into_iter().zip(expected) {
        assert!((a - b).abs() < 0.000001);
    }
}
#[test]
fn reflection_and_singular_transforms_are_detected() {
    let mut m = matrix::IDENTITY;
    m[0] = -2.;
    let transform = Transform::new(m).unwrap();
    assert!(transform.determinant < 0.);
    assert_eq!(transform.normal([1., 0., 0.]).unwrap(), [-1., 0., 0.]);
    m[0] = 0.;
    assert!(Transform::new(m).is_err());
}
