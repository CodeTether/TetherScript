//! Rotation is a world-space yaw in degrees; intensity is linear radiance scaling.
use super::*;
pub(super) fn settings(options: &Value) -> Result<(f32, f32, f32), String> {
    let value = field(options, "environment_rotation");
    let degrees = if matches!(value, Value::Nil) {
        0.
    } else {
        number(&value, "environment_rotation")?
    };
    let angle = degrees.rem_euclid(360.).to_radians();
    let intensity = positive(options, "environment_intensity", 1., 32.)?;
    let active = !matches!(field(options, "environment"), Value::Nil);
    Ok((
        if active { intensity } else { 0. },
        angle.cos(),
        angle.sin(),
    ))
}
