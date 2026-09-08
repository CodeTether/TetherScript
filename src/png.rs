//! Shared dependency-free RGBA PNG encoding for native hosts and GPU readback.
#[path = "browser_agent/host/png.rs"]
mod encoder;
#[path = "browser_agent/host/png_chunk.rs"]
mod png_chunk;
#[path = "browser_agent/host/png_zlib.rs"]
mod png_zlib;
pub(crate) use encoder::encode;
