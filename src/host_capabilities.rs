// Host-capability module declarations included at crate root. Public paths remain
// tetherscript::fs_cap, tetherscript::gpu, etc.; no caller-facing names move.
pub mod computer_cap;
pub mod fs_cap;
pub mod http_cap;
pub mod provider_cap;
pub mod redis_cap;
pub mod rpc_cap;
pub mod socket_cap;

/// Opt-in Vulkan GPU access. Requires both the feature and a runtime grant.
#[cfg(feature = "gpu-vulkan")]
pub mod gpu;

// Common native-host image encoding, also used by the GPU capability.
pub(crate) mod png;
