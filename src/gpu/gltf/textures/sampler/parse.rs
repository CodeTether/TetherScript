//! Validate filter and addressing enums from a glTF sampler.
use super::*;
impl Sampler {
    pub(in crate::gpu::gltf::textures) fn parse(value: &Value) -> Result<Self, String> {
        let mag = match optional(value, "magFilter", 9729)? {
            9728 => Filter::Nearest,
            9729 => Filter::Linear,
            _ => return Err("gltf: invalid sampler.magFilter".into()),
        };
        let (min, mip) = match optional(value, "minFilter", 9987)? {
            9728 => (Filter::Nearest, Mip::None),
            9729 => (Filter::Linear, Mip::None),
            9984 => (Filter::Nearest, Mip::Nearest),
            9985 => (Filter::Linear, Mip::Nearest),
            9986 => (Filter::Nearest, Mip::Linear),
            9987 => (Filter::Linear, Mip::Linear),
            _ => return Err("gltf: invalid sampler.minFilter".into()),
        };
        Ok(Self {
            mag,
            min,
            mip,
            s: wrap(optional(value, "wrapS", 10497)?)?,
            t: wrap(optional(value, "wrapT", 10497)?)?,
        })
    }
}
fn wrap(value: usize) -> Result<Wrap, String> {
    match value {
        10497 => Ok(Wrap::Repeat),
        33071 => Ok(Wrap::Clamp),
        33648 => Ok(Wrap::Mirror),
        _ => Err("gltf: invalid sampler wrap mode".into()),
    }
}
