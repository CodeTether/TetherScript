//! Images come from bufferViews, data URIs, or an explicit options.images map.
use super::*;
mod data;
mod view;
const MAX_ENCODED: usize = 16 * 1024 * 1024;
pub(super) fn bytes(
    asset: &Asset,
    image: &Value,
    options: &Value,
) -> Result<(Vec<u8>, Option<String>), String> {
    let declared = text(&field(image, "mimeType"));
    let view = field(image, "bufferView");
    let uri = field(image, "uri");
    if !matches!(view, Value::Nil) && !matches!(uri, Value::Nil) {
        return Err("gltf: image must not contain both uri and bufferView".into());
    }
    if !matches!(view, Value::Nil) {
        return view::bytes(asset, view, declared);
    }
    let uri = text(&uri).ok_or("gltf: image requires uri or bufferView")?;
    if uri.starts_with("data:") {
        return data::bytes(&uri, declared);
    }
    let data = match field(&field(options, "images"), &uri) {
        Value::Bytes(bytes) if bytes.borrow().len() <= MAX_ENCODED => bytes.borrow().clone(),
        _ => {
            return Err(format!(
                "gltf: image `{uri}` must be supplied as bytes in options.images (no ambient I/O)"
            ))
        }
    };
    Ok((data, declared))
}
