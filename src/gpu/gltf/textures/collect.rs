//! Cache by texture index; charge the full mip chain before decoding pixels.
use super::*;
use std::collections::HashMap;
pub(super) fn load(
    asset: &Asset,
    triangles: &mut [Triangle],
    options: &Value,
    mut budget: usize,
) -> Result<Vec<Texture>, String> {
    let mut textures = vec![Texture::white()];
    let mut cache = HashMap::new();
    for triangle in triangles {
        let Some(id) = triangle.texture else {
            continue;
        };
        if budget < 4 && !cache.contains_key(&id) {
            return Err("gltf: texture grant has no remaining storage".into());
        }
        let slot = if let Some(&slot) = cache.get(&id) {
            slot
        } else {
            if textures.len() > 16 {
                return Err("gltf: referenced texture count exceeds 16".into());
            }
            let descriptor = item(&asset.root, "textures", id)?;
            let sampler = match field(&descriptor, "sampler") {
                Value::Nil => Sampler::parse(&Value::Nil)?,
                v => Sampler::parse(&item(
                    &asset.root,
                    "samplers",
                    index(&v, "texture.sampler")?,
                )?)?,
            };
            let image = item(
                &asset.root,
                "images",
                index(&field(&descriptor, "source"), "texture.source")?,
            )?;
            let (data, mime) = source::bytes(asset, &image, options)?;
            let (texture, cost) = decode::image(&data, mime.as_deref(), sampler, budget)?;
            budget -= cost;
            let slot = textures.len();
            textures.push(texture);
            cache.insert(id, slot);
            slot
        };
        triangle.texture = Some(slot);
    }
    Ok(textures)
}
