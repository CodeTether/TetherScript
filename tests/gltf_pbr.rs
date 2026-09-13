//! Material parsing and real-GPU PBR regression checks.
#![cfg(feature = "gpu-vulkan")]
#[path = "gltf_pbr/hardware.rs"]
mod hardware;
#[path = "gltf_pbr/reference.rs"]
mod reference;
#[path = "gltf_pbr/support.rs"]
mod support;
#[path = "gltf_pbr/validation.rs"]
mod validation;
