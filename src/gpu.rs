//! Opt-in Vulkan hardware discovery, buffer operations, and static glTF previews.
//!
//! Enable `gpu-vulkan`, then explicitly grant `gpu` to a runtime. No loader or
//! device is touched until a granted method is invoked. Software devices are
//! excluded: a successful operation is not a CPU-renderer fallback.
mod authority;
mod compute;
mod context;
mod device;
mod dispatch;
mod fill;
mod gltf;
mod hardware;
mod info;
mod instance;
mod memory;
mod narrow;
mod params;
mod render;
mod selection;
#[cfg(test)]
mod tests;
mod transfer;

/// An explicit grant to one hardware adapter, with a per-operation byte limit.
///
/// # Examples
/// ```
/// use tetherscript::gpu::GpuAuthority;
/// let grant = GpuAuthority::new(0); // No driver access until invocation.
/// ```
pub struct GpuAuthority {
    device: usize,
    max_words: usize,
    max_texture_bytes: usize,
    max_environment_bytes: usize,
}

impl GpuAuthority {
    /// Construct a grant for a hardware-only adapter index.
    ///
    /// # Arguments
    /// * `device` — Index in Vulkan's non-software GPU enumeration.
    /// # Returns
    /// A lazy authority limiting each fill to 1 MiB.
    /// # Examples
    /// ```
    /// let authority = tetherscript::gpu::GpuAuthority::new(0);
    /// ```
    pub fn new(device: usize) -> Self {
        Self {
            device,
            max_words: 262_144,
            max_texture_bytes: 16 * 1024 * 1024,
            max_environment_bytes: 16 * 1024 * 1024,
        }
    }
}
