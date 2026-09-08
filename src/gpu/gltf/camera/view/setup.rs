//! Fit the scene conservatively or honor an explicit eye/target/up camera.
use super::*;
pub(super) fn create(triangles: &[Triangle], options: &Value) -> Result<View, String> {
    let (center, radius) = bounds::sphere(triangles)?;
    let width = optional(options, "width", 256)?;
    let height = optional(options, "height", 256)?;
    if width == 0 || height == 0 {
        return Err("gltf: camera dimensions must be positive".into());
    }
    let aspect = width as f32 / height as f32;
    let fov = match field(options, "fov") {
        Value::Nil => 45.,
        v => number(&v, "fov")?,
    };
    if !(1.0..179.0).contains(&fov) {
        return Err("gltf: fov must be between 1 and 179 degrees".into());
    }
    let half = fov.to_radians() * 0.5;
    let scale = 1.0 / half.tan();
    let distance = radius / half.sin() / aspect.min(1.0) * 1.1;
    let direction = normalize([1.6, 1.1, 2.2])?;
    let default_eye = std::array::from_fn(|i| center[i] + direction[i] * distance);
    let eye = vector(&field(options, "eye"), default_eye, "eye")?;
    let target = vector(&field(options, "target"), center, "target")?;
    let forward = normalize(sub(target, eye))?;
    let right = normalize(cross(
        forward,
        vector(&field(options, "up"), [0., 1., 0.], "up")?,
    ))?;
    let up = cross(right, forward);
    let delta = sub(eye, center);
    let near = (radius * 0.01).max(0.0001);
    let far = (dot(delta, delta).sqrt() + radius * 10.0).max(near + 1.0);
    Ok(View {
        eye,
        forward,
        right,
        up,
        scale,
        aspect,
        near,
        far,
    })
}
