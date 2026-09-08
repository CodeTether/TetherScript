//! Node matrix or translation/quaternion/scale transforms.
use super::{json::*, matrix::*};
use crate::value::Value;
pub(super) fn local(node: &Value) -> Result<Matrix, String> {
    if !matches!(field(node, "matrix"), Value::Nil) {
        for name in ["translation", "rotation", "scale"] {
            if !matches!(field(node, name), Value::Nil) {
                return Err("gltf: node cannot combine matrix and TRS".into());
            }
        }
        let m = vector(&field(node, "matrix"), IDENTITY, "node.matrix")?;
        if m[3] != 0. || m[7] != 0. || m[11] != 0. || m[15] != 1. {
            return Err("gltf: node matrix must be affine".into());
        }
        return Ok(m);
    }
    let t = vector(&field(node, "translation"), [0.; 3], "translation")?;
    let s = vector(&field(node, "scale"), [1.; 3], "scale")?;
    let q = vector(&field(node, "rotation"), [0., 0., 0., 1.], "rotation")?;
    let length = q.iter().map(|x| x * x).sum::<f32>().sqrt();
    if length < 1e-12 || !length.is_finite() {
        return Err("gltf: invalid rotation quaternion".into());
    }
    let [x, y, z, w] = q.map(|v| v / length);
    Ok([
        (1. - 2. * (y * y + z * z)) * s[0],
        2. * (x * y + z * w) * s[0],
        2. * (x * z - y * w) * s[0],
        0.,
        2. * (x * y - z * w) * s[1],
        (1. - 2. * (x * x + z * z)) * s[1],
        2. * (y * z + x * w) * s[1],
        0.,
        2. * (x * z + y * w) * s[2],
        2. * (y * z - x * w) * s[2],
        (1. - 2. * (x * x + y * y)) * s[2],
        0.,
        t[0],
        t[1],
        t[2],
        1.,
    ])
}
