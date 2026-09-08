//! Allocate a single primary transfer command buffer and completion fence.
use super::Transfer;
use crate::gpu::{device::Device, instance::failure};
use ash::vk;

pub(super) fn new(device: &Device) -> Result<Transfer<'_>, String> {
    let info = vk::CommandPoolCreateInfo::default()
        .queue_family_index(device.context.family)
        .flags(vk::CommandPoolCreateFlags::TRANSIENT);
    let pool = unsafe { device.raw.create_command_pool(&info, None) }
        .map_err(|e| failure("create command pool", e))?;
    let mut transfer = Transfer {
        device,
        pool,
        fence: vk::Fence::null(),
        command: vk::CommandBuffer::null(),
        submitted: false,
    };
    let info = vk::CommandBufferAllocateInfo::default()
        .command_pool(pool)
        .level(vk::CommandBufferLevel::PRIMARY)
        .command_buffer_count(1);
    transfer.command = unsafe { device.raw.allocate_command_buffers(&info) }
        .map_err(|e| failure("allocate command buffer", e))?[0];
    transfer.fence = unsafe {
        device
            .raw
            .create_fence(&vk::FenceCreateInfo::default(), None)
    }
    .map_err(|e| failure("create fence", e))?;
    Ok(transfer)
}

// Transfer's Drop frees any resources created before an error above.
