//! Independent f64 single-light GGX calculation for the center sample.
fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a.into_iter().zip(b).map(|(a, b)| a * b).sum()
}
fn unit(v: [f64; 3]) -> [f64; 3] {
    let length = dot(v, v).sqrt();
    v.map(|x| x / length)
}
pub fn srgb(linear: f64) -> u8 {
    let encoded = if linear <= 0.0031308 {
        linear * 12.92
    } else {
        1.055 * linear.powf(1. / 2.4) - 0.055
    };
    (encoded.clamp(0., 1.) * 255.).round() as u8
}
pub fn sample(base: [f64; 3], metal: f64, rough: f64, n: [f64; 3], light: [f64; 3]) -> [u8; 3] {
    let v = unit([-0.015625, 0.015625, 1.]);
    let n = unit(n);
    let l = unit(light);
    let h = unit(std::array::from_fn(|i| v[i] + l[i]));
    let nv = dot(n, v).max(0.);
    let nl = dot(n, l).max(0.);
    let nh = dot(n, h).max(0.);
    let vh = dot(v, h).max(0.);
    let a2 = rough.powi(4).max(0.002025f64.powi(2));
    let d = a2 / (std::f64::consts::PI * (nh * nh * (a2 - 1.) + 1.).powi(2));
    let visibility = 0.5
        / (nl * (nv * nv * (1. - a2) + a2).sqrt() + nv * (nl * nl * (1. - a2) + a2).sqrt())
            .max(1e-7);
    std::array::from_fn(|i| {
        let f0 = 0.04 * (1. - metal) + base[i] * metal;
        let f = f0 + (1. - f0) * (1. - vh).powi(5);
        let radiance =
            ((1. - f) * (1. - metal) * base[i] / std::f64::consts::PI + d * visibility * f) * nl;
        srgb(radiance / (1. + radiance))
    })
}
pub fn assert_rgb(actual: [u8; 4], expected: [u8; 3]) {
    for (a, e) in actual[..3].iter().zip(expected) {
        assert!(
            (i32::from(*a) - i32::from(e)).abs() <= 2,
            "actual={actual:?}, expected={expected:?}"
        );
    }
    assert_eq!(actual[3], 255);
}
