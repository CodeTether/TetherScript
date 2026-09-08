//! These checks use the real Vulkan device and are explicitly opt-in for CI.
use super::support::*;
use tetherscript::value::Value;

#[path = "hardware/depth.rs"]
mod depth;
#[path = "hardware/format_equivalence.rs"]
mod format_equivalence;
