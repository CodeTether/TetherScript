//! Resolve and decode a single bounded material texture.
use super::*;
pub(super) fn load(
    asset: &Asset,
    id: usize,
    options: &Value,
    budget: usize,
) -> Result<(Texture, usize), String> {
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
    decode::image(&data, mime.as_deref(), sampler, budget)
}
