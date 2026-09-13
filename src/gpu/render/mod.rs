//! Offscreen GPU glTF preview rendering with color/depth attachments and readback.
mod api;
mod commands;
mod copy;
mod image;
mod image_allocate;
mod pipeline;
mod pipeline_create;
mod pipeline_state;
mod render_pass;
mod targets;
mod textures;
mod vertices;
use super::{device::Device, memory::Buffer, transfer::Transfer};
pub(super) use api::invoke;
fn draw(
    index: usize,
    model: &super::gltf::Model,
    width: u32,
    height: u32,
) -> Result<Vec<u8>, String> {
    let device = Device::graphics(index)?;
    let input = vertices::upload(&device, model)?;
    let output = Buffer::new(&device, width as usize * height as usize * 4)?;
    let targets = targets::Targets::new(&device, width, height)?;
    let textures = textures::Textures::new(&device, &model.textures)?;
    let pipeline = pipeline::Pipeline::new(&device, targets.pass, width, height, textures.layout)?;
    let mut transfer = Transfer::new(&device)?;
    commands::record(
        &transfer,
        &targets,
        &pipeline,
        &input,
        &output,
        &model.batches,
        &textures,
    )?;
    transfer.submit()?;
    output.read()
}
