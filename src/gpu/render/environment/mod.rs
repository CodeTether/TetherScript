//! GPU environment preparation and lifetime ownership, independent of material maps.
mod allocation;
mod compute;
mod image;
mod prepare;
mod transition;
mod upload;
use crate::gpu::{
    device::Device, gltf::environment as data, instance::failure, memory::Buffer,
    transfer::Transfer,
};
use ash::vk;
use image::Image;
pub(super) struct Environment<'a> {
    pub diffuse: Image<'a>,
    pub specular: Image<'a>,
    pub lut: Image<'a>,
}
impl<'a> Environment<'a> {
    pub(super) fn new(device: &'a Device, source: &data::Environment) -> Result<Self, String> {
        prepare::new(device, source)
    }
}
