//! Texture storage is cached by index AND color role, never by image alone.
use super::*;
use std::collections::HashMap;
mod one;
pub(super) fn load(
    asset: &Asset,
    triangles: &mut [Triangle],
    options: &Value,
    mut budget: usize,
) -> Result<Vec<Texture>, String> {
    let mut textures = vec![Texture::white()];
    let mut cache = HashMap::new();
    for triangle in triangles {
        for channel in 0..5 {
            let Some(id) = triangle.material.textures[channel] else {
                continue;
            };
            let srgb = channel == 0 || channel == 4;
            let key = (id, srgb);
            let slot = if let Some(&slot) = cache.get(&key) {
                slot
            } else {
                if budget < 4 {
                    return Err("gltf: texture grant has no remaining storage".into());
                }
                if textures.len() > 16 {
                    return Err("gltf: referenced texture/color-role count exceeds 16".into());
                }
                let (mut texture, cost) = one::load(asset, id, options, budget)?;
                texture.srgb = srgb;
                budget -= cost;
                let slot = textures.len();
                textures.push(texture);
                cache.insert(key, slot);
                slot
            };
            triangle.material.textures[channel] = Some(slot);
        }
    }
    Ok(textures)
}
