//! Fill normals and tangent frames; preserve outward winding under reflection.
use super::super::matrix::{cross, dot, normalize, sub};
use super::*;
mod authored;
mod generated;
pub(super) fn fill(
    t: &mut Triangle,
    data: &primitive::Data<'_>,
    transform: &normals::Transform,
    ids: [usize; 3],
    local: [[f32; 3]; 3],
) -> Result<(), String> {
    let face =
        normalize(cross(sub(local[1], local[0]), sub(local[2], local[0]))).unwrap_or([0., 1., 0.]);
    for (i, id) in ids.into_iter().enumerate() {
        let n = if let Some(a) = &data.normals {
            let v = a.values(id)?;
            [v[0], v[1], v[2]]
        } else {
            face
        };
        t.normals[i] = transform.normal(n)?;
        if let Some(a) = &data.tangents {
            t.tangents[i] = authored::tangent(a.values(id)?, t.normals[i], transform)?;
        }
    }
    if data.tangents.is_none() && t.material.textures[2].is_some() {
        generated::fill(t)?;
    }
    if transform.determinant < 0. {
        t.points.swap(1, 2);
        t.colors.swap(1, 2);
        t.uv.swap(1, 2);
        t.normals.swap(1, 2);
        t.tangents.swap(1, 2);
    }
    Ok(())
}
