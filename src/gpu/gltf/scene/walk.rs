//! Checked traversal of one node and its descendants.
use super::*;
pub(super) fn visit(
    asset: &Asset,
    id: usize,
    parent: matrix::Matrix,
    depth: usize,
    visited: &mut HashSet<usize>,
    out: &mut Vec<Triangle>,
) -> Result<(), String> {
    if depth > 64 || visited.len() >= 10000 || !visited.insert(id) {
        return Err("gltf: cyclic/shared node or scene traversal limit exceeded".into());
    }
    let node = item(&asset.root, "nodes", id)?;
    if !matches!(field(&node, "skin"), Value::Nil) {
        return Err("gltf: skinned nodes are not supported".into());
    }
    let world = matrix::multiply(parent, transform::local(&node)?);
    if !matches!(field(&node, "mesh"), Value::Nil) {
        mesh::append(
            asset,
            index(&field(&node, "mesh"), "node.mesh")?,
            world,
            out,
        )?;
    }
    for child in list(&field(&node, "children"), "children")? {
        visit(
            asset,
            index(&child, "node.children")?,
            world,
            depth + 1,
            visited,
            out,
        )?;
    }
    Ok(())
}
