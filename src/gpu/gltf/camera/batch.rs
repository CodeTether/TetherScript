//! Adjacent triangles sharing a material use one descriptor bind and draw.
use super::super::Batch;
pub(super) fn append(batches: &mut Vec<Batch>, material: usize, first: u32) {
    if let Some(last) = batches.last_mut().filter(|b| b.material == material) {
        last.count += 3;
    } else {
        batches.push(Batch {
            first,
            count: 3,
            material,
        });
    }
}
