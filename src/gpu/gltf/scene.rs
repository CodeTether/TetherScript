//! Traverse the selected scene with cycle/depth limits and static-feature checks.
use super::{json::*, matrix, mesh, transform, Asset, Triangle};
use crate::value::Value;
use std::collections::HashSet;
mod walk;
use walk::visit;
pub(super) fn load(asset: &Asset) -> Result<Vec<Triangle>, String> {
    for extension in list(
        &field(&asset.root, "extensionsRequired"),
        "extensionsRequired",
    )? {
        if text(&extension).as_deref() != Some("KHR_materials_unlit") {
            return Err(format!(
                "gltf: unsupported required extension {}",
                extension
            ));
        }
    }
    if !list(&field(&asset.root, "animations"), "animations")?.is_empty()
        || !list(&field(&asset.root, "skins"), "skins")?.is_empty()
    {
        return Err("gltf: animation/skinning is not supported by static preview".into());
    }
    let scene = item(&asset.root, "scenes", optional(&asset.root, "scene", 0)?)?;
    let mut out = vec![];
    let mut visited = HashSet::new();
    for node in list(&field(&scene, "nodes"), "scene.nodes")? {
        visit(
            asset,
            index(&node, "node")?,
            matrix::IDENTITY,
            0,
            &mut visited,
            &mut out,
        )?;
    }
    if out.is_empty() {
        return Err("gltf: selected scene contains no triangles".into());
    }
    Ok(out)
}
