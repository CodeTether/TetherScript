//! These tests execute the real Vulkan pipeline, not a mock renderer.
use super::{reference::*, support::*};

#[path = "hardware/coverage.rs"]
mod coverage;
#[path = "hardware/cutoff.rs"]
mod cutoff;
#[path = "hardware/linear.rs"]
mod linear;
#[path = "hardware/mask.rs"]
mod mask;
#[path = "hardware/occlusion.rs"]
mod occlusion;
#[path = "hardware/order.rs"]
mod order;
#[path = "hardware/pbr.rs"]
mod pbr;
