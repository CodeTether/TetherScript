//! Independent source-over reference in linear display RGB.
pub fn srgb(value: f64) -> u8 {
    let v = if value <= 0.0031308 {
        12.92 * value
    } else {
        1.055 * value.powf(1. / 2.4) - 0.055
    };
    (v.clamp(0., 1.) * 255.).round() as u8
}
pub fn assert_rgb(actual: [u8; 4], linear: [f64; 3]) {
    let expected = linear.map(srgb);
    for (a, b) in actual[..3].iter().zip(expected) {
        assert!(
            (i32::from(*a) - i32::from(b)).abs() <= 2,
            "actual={actual:?}, expected={expected:?}"
        );
    }
    assert_eq!(actual[3], 255);
}
