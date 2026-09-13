//! Triangle-local tangent generation for normal maps without a TANGENT stream.
use super::*;
pub(super) fn fill(t: &mut Triangle) -> Result<(), String> {
    let du = [t.uv[1][0] - t.uv[0][0], t.uv[1][1] - t.uv[0][1]];
    let dv = [t.uv[2][0] - t.uv[0][0], t.uv[2][1] - t.uv[0][1]];
    let d = du[0] * dv[1] - du[1] * dv[0];
    if !d.is_finite() || d.abs() < 1e-12 {
        return Err("gltf: degenerate UVs cannot produce normal-map tangents".into());
    }
    let e1 = sub(t.points[1], t.points[0]);
    let e2 = sub(t.points[2], t.points[0]);
    let tangent = normalize(std::array::from_fn(|i| (e1[i] * dv[1] - e2[i] * du[1]) / d))?;
    let bitangent = std::array::from_fn(|i| (e2[i] * du[0] - e1[i] * dv[0]) / d);
    for i in 0..3 {
        let sign = if dot(cross(t.normals[i], tangent), bitangent) < 0. {
            -1.
        } else {
            1.
        };
        t.tangents[i] = [tangent[0], tangent[1], tangent[2], sign];
    }
    Ok(())
}
