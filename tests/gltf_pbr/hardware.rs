//! Opt-in actual-device material tests, not mocked rasterization.
use super::{reference::*, support::*};

#[path = "hardware/brdf.rs"]
mod brdf;
#[path = "hardware/color_roles.rs"]
mod color_roles;
#[path = "hardware/indirect.rs"]
mod indirect;
#[path = "hardware/mr_channels.rs"]
mod mr_channels;
#[path = "hardware/normal_map.rs"]
mod normal_map;
#[path = "hardware/normal_transform.rs"]
mod normal_transform;
#[path = "hardware/sidedness.rs"]
mod sidedness;

#[path = "hardware/tangents.rs"]
mod tangents;
