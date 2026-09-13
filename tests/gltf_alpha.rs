//! Native glTF alpha-mode validation and explicit real-GPU pixel checks.
#![cfg(feature = "gpu-vulkan")]
#[path = "gltf_alpha/hardware.rs"]
mod hardware;
#[path = "gltf_alpha/hardware_depth.rs"]
mod hardware_depth;
#[path = "gltf_alpha/reference.rs"]
mod reference;
#[path = "gltf_alpha/support.rs"]
mod support;
#[path = "gltf_alpha/validation.rs"]
mod validation;
