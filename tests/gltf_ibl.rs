//! Bounded HDR validation and explicit real-GPU IBL rendering checks.
#![cfg(feature = "gpu-vulkan")]
#[path = "gltf_ibl/hardware.rs"]
mod hardware;
#[path = "gltf_ibl/support.rs"]
mod support;
#[path = "gltf_ibl/validation.rs"]
mod validation;
