//! Validate and transform an authored tangent, retaining orientation under mirrors.
use super::*;
pub(super) fn tangent(
    values: Vec<f32>,
    normal: [f32; 3],
    transform: &normals::Transform,
) -> Result<[f32; 4], String> {
    if values[3] != 1. && values[3] != -1. {
        return Err("gltf: TANGENT.w must be -1 or 1".into());
    }
    let dir = transform.tangent([values[0], values[1], values[2]])?;
    let perpendicular = cross(normal, dir);
    if dot(perpendicular, perpendicular) < 1e-12 {
        return Err("gltf: TANGENT must not be parallel to NORMAL".into());
    }
    Ok([
        dir[0],
        dir[1],
        dir[2],
        values[3] * transform.determinant.signum(),
    ])
}
