//! Stage linear HDR texels for the environment upload.
use super::*;

pub(super) fn new<'a>(device: &'a Device, data: &data::Environment) -> Result<Buffer<'a>, String> {
    let staging = Buffer::with_usage(
        device,
        data.pixels.len() * 16,
        vk::BufferUsageFlags::TRANSFER_SRC,
    )?;
    let bytes = data
        .pixels
        .iter()
        .flatten()
        .flat_map(|value| value.to_ne_bytes())
        .collect::<Vec<_>>();
    staging.write(&bytes)?;
    Ok(staging)
}
