//! Color/emissive textures are sRGB; scalar and vector data textures are linear.
use super::*;
pub(super) fn of(texture: &Texture) -> vk::Format {
    if texture.srgb {
        vk::Format::R8G8B8A8_SRGB
    } else {
        vk::Format::R8G8B8A8_UNORM
    }
}
