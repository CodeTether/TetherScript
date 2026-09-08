//! One bounded fill round trip; the CPU reads bytes but does not generate them.
use super::{device::Device, memory::Buffer, transfer::Transfer};

pub(super) fn run(index: usize, words: usize, word: u32) -> Result<Vec<u8>, String> {
    let size = words
        .checked_mul(4)
        .ok_or("gpu.fill: byte count overflow")?;
    if size == 0 {
        return Ok(Vec::new());
    }
    let device = Device::open(index)?;
    let buffer = Buffer::new(&device, size)?;
    let mut transfer = Transfer::new(&device)?;
    transfer.fill(&buffer, word)?;
    buffer.read()
}

// Reverse local-drop order retires commands/fences, then the buffer and memory,
// then the logical device and its instance. An error follows the same ordering.
