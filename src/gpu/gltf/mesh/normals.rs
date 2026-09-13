//! Affine inverse-transpose normals and mirrored-instance handedness.
use super::super::matrix::{cross, dot, normalize};
use super::*;
pub(super) struct Transform {
    world: matrix::Matrix,
    cofactors: [[f32; 3]; 3],
    pub determinant: f32,
}
impl Transform {
    pub(super) fn new(world: matrix::Matrix) -> Result<Self, String> {
        let a = [world[0], world[1], world[2]];
        let b = [world[4], world[5], world[6]];
        let c = [world[8], world[9], world[10]];
        let cofactors = [cross(b, c), cross(c, a), cross(a, b)];
        let determinant = dot(a, cofactors[0]);
        if !determinant.is_finite() || determinant.abs() < 1e-20 {
            return Err("gltf: singular/non-finite normal transform".into());
        }
        Ok(Self {
            world,
            cofactors,
            determinant,
        })
    }
    pub(super) fn normal(&self, n: [f32; 3]) -> Result<[f32; 3], String> {
        normalize(std::array::from_fn(|i| {
            (self.cofactors[0][i] * n[0]
                + self.cofactors[1][i] * n[1]
                + self.cofactors[2][i] * n[2])
                / self.determinant
        }))
    }
    pub(super) fn tangent(&self, t: [f32; 3]) -> Result<[f32; 3], String> {
        normalize(std::array::from_fn(|i| {
            self.world[i] * t[0] + self.world[4 + i] * t[1] + self.world[8 + i] * t[2]
        }))
    }
}

#[cfg(test)]
mod tests;
