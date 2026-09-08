//! World-space bounds used by the default fit camera.
use super::*;
pub(super) fn sphere(triangles: &[Triangle]) -> Result<([f32; 3], f32), String> {
    let mut low = [f32::INFINITY; 3];
    let mut high = [f32::NEG_INFINITY; 3];
    for t in triangles {
        for p in t.points {
            for k in 0..3 {
                low[k] = low[k].min(p[k]);
                high[k] = high[k].max(p[k]);
            }
        }
    }
    let center = std::array::from_fn(|i| low[i] * 0.5 + high[i] * 0.5);
    let delta = sub(high, center);
    let radius = dot(delta, delta).sqrt().max(0.01);
    if !radius.is_finite() {
        return Err("gltf: non-finite scene extent".into());
    }
    Ok((center, radius))
}
