//! Deterministic preview lighting in linear radiance units, not an implicit IBL.
use super::{json::*, matrix::*};
use crate::value::Value;
mod environment;
pub(in crate::gpu) struct Lighting {
    pub eye: [f32; 3],
    pub direction: [f32; 3],
    pub color: [f32; 3],
    pub intensity: f32,
    pub ambient: f32,
    pub exposure: f32,
    pub environment: [f32; 4],
}
impl Lighting {
    pub(super) fn new(eye: [f32; 3], options: &Value) -> Result<Self, String> {
        let direction = normalize(vector(
            &field(options, "light_direction"),
            [0.4, 0.8, 1.],
            "light_direction",
        )?)?;
        let color = vector(&field(options, "light_color"), [1.; 3], "light_color")?;
        if color.iter().any(|c| *c < 0. || *c > 16.) {
            return Err("gltf: light_color must be in 0..=16".into());
        }
        let (strength, cos, sin) = environment::settings(options)?;
        let lod = if matches!(field(options, "environment"), Value::Nil) {
            -1.
        } else {
            (super::environment::PREFILTER_LEVELS - 1) as f32
        };
        Ok(Self {
            environment: [strength, cos, sin, lod],
            eye,
            direction,
            color,
            intensity: positive(options, "light_intensity", 3., 100.)?,
            ambient: positive(options, "ambient", 0.03, 1.)?,
            exposure: positive(options, "exposure", 1., 16.)?,
        })
    }
}
fn positive(o: &Value, name: &str, default: f32, max: f32) -> Result<f32, String> {
    let n = match field(o, name) {
        Value::Nil => default,
        v => number(&v, name)?,
    };
    if n < 0. || n > max {
        return Err(format!("gltf: {name} must be in 0..={max}"));
    }
    Ok(n)
}
