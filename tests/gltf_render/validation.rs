//! Rejections occur before device creation and require no GPU in ordinary CI.
use super::support::*;
use tetherscript::value::Value;

#[path = "validation/accessor_bounds.rs"]
mod accessor_bounds;
#[path = "validation/external_buffers.rs"]
mod external_buffers;
#[path = "validation/materials.rs"]
mod materials;
#[path = "validation/request_limits.rs"]
mod request_limits;
#[path = "validation/scene_cycles.rs"]
mod scene_cycles;

#[path = "validation/buffer_budget.rs"]
mod buffer_budget;
