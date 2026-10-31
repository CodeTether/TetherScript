//! One operation-scoped storage buffer, pipeline and fenced submission.
use super::kernel::Kernel;
use crate::gpu::{device::Device, memory::Buffer, transfer::Transfer};
use ash::vk;

pub(super) fn add(index: usize, count: usize, bytes: &[u8]) -> Result<Vec<u8>, String> {
    let device = Device::compute(index)?;
    let groups = count.div_ceil(64);
    let limits = device.context.properties.limits;
    if bytes.len() > limits.max_storage_buffer_range as usize
        || groups > limits.max_compute_work_group_count[0] as usize
        || limits.max_compute_work_group_size[0] < 64
        || limits.max_compute_work_group_invocations < 64
    {
        return Err("gpu.vector_add: payload or dispatch exceeds device compute limits".into());
    }
    let buffer = Buffer::with_usage(&device, bytes.len(), vk::BufferUsageFlags::STORAGE_BUFFER)?;
    buffer.write(bytes)?;
    let kernel = Kernel::new(&device, &buffer)?;
    // Drop transfer first: even an unsuccessful wait retires work before resources.
    let mut transfer = Transfer::new(&device)?;
    kernel.record(&transfer, count as u32)?;
    transfer.submit()?;
    let readback = buffer.read()?;
    Ok(readback[count * 8..].to_vec())
}
