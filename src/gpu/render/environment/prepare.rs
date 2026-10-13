//! One fenced command submission prepares diffuse/specular maps and the BRDF LUT.
use super::*;
mod staging;
mod submit;
pub(super) fn new<'a>(
    device: &'a Device,
    data: &data::Environment,
) -> Result<Environment<'a>, String> {
    let mut budget = data.allocation_limit;
    let source = Image::new(device, data.width, data.height, 1, true, &mut budget)?;
    let diffuse = Image::new(
        device,
        data::DIFFUSE_WIDTH,
        data::DIFFUSE_HEIGHT,
        1,
        true,
        &mut budget,
    )?;
    let specular = Image::new(
        device,
        data::PREFILTER_WIDTH,
        data::PREFILTER_HEIGHT,
        data::PREFILTER_LEVELS,
        true,
        &mut budget,
    )?;
    let lut = Image::new(
        device,
        data::LUT_SIZE,
        data::LUT_SIZE,
        1,
        false,
        &mut budget,
    )?;
    let staging = staging::new(device, data)?;
    let kernel = compute::Kernel::new(device, &source, &diffuse, &specular, &lut)?;
    let output = Environment {
        diffuse,
        specular,
        lut,
    };
    submit::run(device, &source, data, &output, &staging, &kernel)?;
    Ok(output)
}
