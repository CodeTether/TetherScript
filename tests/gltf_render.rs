//! Native loader/security tests and opt-in real-GPU rendering checks.
#![cfg(feature = "gpu-vulkan")]
#[path = "gltf_render/hardware.rs"]
mod hardware;
#[path = "gltf_render/support.rs"]
mod support;
#[path = "gltf_render/validation.rs"]
mod validation;
