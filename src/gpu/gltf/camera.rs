//! Project static preview geometry; Vulkan handles clipping and depth ordering.
use super::{json::*, matrix::*, Model, Triangle, Vertex};
use crate::value::Value;
mod bounds;
mod view;
pub(super) fn project(triangles: Vec<Triangle>, options: &Value) -> Result<Model, String> {
    let view = view::View::new(&triangles, options)?;
    let unlit = matches!(field(options, "unlit"), Value::Bool(true));
    let light = normalize([0.4, 0.8, 1.0])?;
    let count = triangles.len();
    let mut vertices = Vec::with_capacity(count * 3);
    for t in triangles {
        let n = normalize(cross(
            sub(t.points[1], t.points[0]),
            sub(t.points[2], t.points[0]),
        ))
        .unwrap_or([0., 1., 0.]);
        let shade = if unlit || t.unlit {
            1.0
        } else {
            0.25 + 0.75 * dot(n, light).abs()
        };
        for i in 0..3 {
            let position = view.project(t.points[i])?;
            let color = [
                t.colors[i][0] * shade,
                t.colors[i][1] * shade,
                t.colors[i][2] * shade,
                1.0,
            ];
            vertices.push(Vertex { position, color });
        }
    }
    Ok(Model {
        vertices,
        triangles: count,
    })
}
