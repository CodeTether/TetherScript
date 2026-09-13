//! Opaque/cutout triangles precede stable back-to-front transparent triangles.
//! Centroid sorting is bounded and deterministic, not order-independent rendering.
use super::super::material::Alpha;
use super::*;
#[cfg(test)]
mod tests;
pub(super) fn triangles(mut triangles: Vec<Triangle>, view: &view::View) -> Vec<Triangle> {
    triangles.sort_by(|a, b| {
        let blend_a = a.material.alpha == Alpha::Blend;
        let blend_b = b.material.alpha == Alpha::Blend;
        blend_a.cmp(&blend_b).then_with(|| {
            if blend_a && blend_b {
                depth(b, view).total_cmp(&depth(a, view))
            } else {
                std::cmp::Ordering::Equal
            }
        })
    });
    triangles
}
fn depth(t: &Triangle, view: &view::View) -> f64 {
    // f64 accumulation avoids overflowing finite f32 world positions.
    let center = std::array::from_fn::<_, 3, _>(|i| {
        t.points.iter().map(|p| f64::from(p[i]) / 3.0).sum::<f64>()
    });
    center
        .iter()
        .enumerate()
        .map(|(i, value)| (value - f64::from(view.eye[i])) * f64::from(view.forward[i]))
        .sum()
}
