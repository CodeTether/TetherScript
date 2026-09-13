//! Expand indexed positions, vertex colors and UVs into one triangle.
use super::*;
pub(super) fn fill(
    triangle: &mut Triangle,
    data: &primitive::Data<'_>,
    uv: &Option<Accessor<'_>>,
    world: matrix::Matrix,
    normal_transform: &normals::Transform,
    start: usize,
) -> Result<(), String> {
    let mut ids = [0; 3];
    let mut local = [[0.; 3]; 3];
    for corner in 0..3 {
        let id = if let Some(a) = &data.indices {
            a.index(start + corner)?
        } else {
            start + corner
        };
        if let Some(a) = &uv {
            let values = a.values(id)?;
            triangle.uv[corner] = [values[0], values[1]];
        }
        ids[corner] = id;
        let p = data.positions.values(id)?;
        local[corner] = [p[0], p[1], p[2]];
        triangle.points[corner] = matrix::point(world, [p[0], p[1], p[2]])?;
        if let Some(a) = &data.colors {
            for (channel, v) in a.values(id)?.iter().enumerate() {
                if !(0.0..=1.0).contains(v) {
                    return Err("gltf: COLOR_0 components must be in 0..=1".into());
                }
                triangle.colors[corner][channel] *= v;
            }
        }
    }
    frame::fill(triangle, data, normal_transform, ids, local)
}
