//! Deduplicate bounded material states after the draw order has been established.
use super::super::material::Material;
pub(super) fn slot(materials: &mut Vec<Material>, material: &Material) -> Result<usize, String> {
    if let Some(index) = materials.iter().position(|m| m == material) {
        return Ok(index);
    }
    if materials.len() >= 256 {
        return Err("gltf: rendered material count exceeds 256".into());
    }
    materials.push(material.clone());
    Ok(materials.len() - 1)
}
