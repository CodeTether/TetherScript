//! Column-major glTF matrix multiplication and point transformation.
pub(super) type Matrix = [f32; 16];
pub(super) const IDENTITY: Matrix = [
    1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1.,
];
pub(super) fn multiply(a: Matrix, b: Matrix) -> Matrix {
    let mut out = [0.; 16];
    for col in 0..4 {
        for row in 0..4 {
            for k in 0..4 {
                out[col * 4 + row] += a[k * 4 + row] * b[col * 4 + k];
            }
        }
    }
    out
}
pub(super) fn point(m: Matrix, p: [f32; 3]) -> Result<[f32; 3], String> {
    let mut out = [0.; 3];
    for row in 0..3 {
        out[row] = m[row] * p[0] + m[4 + row] * p[1] + m[8 + row] * p[2] + m[12 + row];
    }
    if out.iter().all(|v| v.is_finite()) {
        Ok(out)
    } else {
        Err("gltf: transformed position is non-finite".into())
    }
}
pub(super) fn sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
pub(super) fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
pub(super) fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
pub(super) fn normalize(a: [f32; 3]) -> Result<[f32; 3], String> {
    let n = dot(a, a).sqrt();
    if n < 1e-12 || !n.is_finite() {
        return Err("gltf: degenerate camera/vector".into());
    }
    Ok(a.map(|v| v / n))
}
