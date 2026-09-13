//! UV accessors use FLOAT or normalized unsigned VEC2 with matching vertex count.
use super::*;
pub(super) fn accessor<'a>(
    asset: &'a Asset,
    primitive: &Value,
    count: usize,
    needed: bool,
) -> Result<Option<Accessor<'a>>, String> {
    if !needed {
        return Ok(None);
    }
    let attrs = field(primitive, "attributes");
    let a = Accessor::new(asset, index(&field(&attrs, "TEXCOORD_0"), "TEXCOORD_0")?)?;
    if a.components != 2
        || a.count != count
        || (!matches!(a.kind, 5126) && (!matches!(a.kind, 5121 | 5123) || !a.normalized))
    {
        return Err(
            "gltf: TEXCOORD_0 must be FLOAT or normalized unsigned VEC2 matching POSITION".into(),
        );
    }
    Ok(Some(a))
}
