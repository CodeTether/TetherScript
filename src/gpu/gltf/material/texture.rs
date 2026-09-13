//! Each core PBR channel uses TEXCOORD_0; unsupported transforms stay explicit.
use super::*;
pub(super) fn index_of(info: &Value) -> Result<Option<usize>, String> {
    if matches!(info, Value::Nil) {
        return Ok(None);
    }
    if optional(info, "texCoord", 0)? != 0 {
        return Err("gltf: PBR textures require TEXCOORD_0".into());
    }
    if !matches!(field(info, "extensions"), Value::Nil) {
        return Err("gltf: texture-info extensions are unsupported".into());
    }
    Ok(Some(index(&field(info, "index"), "texture.index")?))
}
