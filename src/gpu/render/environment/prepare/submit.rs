//! Fenced upload and preparation before any fragment reads.
use super::*;
pub(super) fn run(
    device: &Device,
    source: &Image<'_>,
    data: &data::Environment,
    output: &Environment<'_>,
    staging: &Buffer<'_>,
    kernel: &compute::Kernel<'_>,
) -> Result<(), String> {
    let mut transfer = Transfer::new(device)?;
    let begin =
        vk::CommandBufferBeginInfo::default().flags(vk::CommandBufferUsageFlags::ONE_TIME_SUBMIT);
    unsafe { device.raw.begin_command_buffer(transfer.command, &begin) }
        .map_err(|e| failure("begin environment preparation", e))?;
    upload::record(&transfer, &source, data, &staging);
    for image in [&output.diffuse, &output.specular, &output.lut] {
        transition::image(
            &transfer,
            image,
            vk::ImageLayout::UNDEFINED,
            vk::ImageLayout::GENERAL,
        );
    }
    kernel.record(&transfer);
    for image in [&output.diffuse, &output.specular, &output.lut] {
        transition::image(
            &transfer,
            image,
            vk::ImageLayout::GENERAL,
            vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL,
        );
    }
    unsafe { device.raw.end_command_buffer(transfer.command) }
        .map_err(|e| failure("end environment preparation", e))?;
    transfer.submit()
}
