//! Real capability validation plus explicitly opt-in NVIDIA image checks.
#![cfg(feature = "gpu-vulkan")]
#[path = "gltf_textures/equivalence.rs"]
mod equivalence;
#[path = "gltf_textures/hardware.rs"]
mod hardware;
#[path = "gltf_textures/support.rs"]
mod support;
#[path = "gltf_textures/validation.rs"]
mod validation;
