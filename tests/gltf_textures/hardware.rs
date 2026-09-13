//! Explicitly run these tests on Vulkan hardware; no fixtures mock the GPU.
use super::support::*;
const BUDGET: usize = 16 * 1024 * 1024;

#[path = "hardware/mips.rs"]
mod mips;
#[path = "hardware/srgb.rs"]
mod srgb;
#[path = "hardware/uv.rs"]
mod uv;
#[path = "hardware/wrap.rs"]
mod wrap;

#[path = "hardware/lifecycle.rs"]
mod lifecycle;
