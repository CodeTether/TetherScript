//! Ordering uses view depth, not radial distance, with stable ties.
use super::*;
use crate::gpu::gltf::{material, Asset};
fn triangle(x: f32, z: f32, alpha: Alpha) -> Triangle {
    let asset = Asset {
        root: Value::Nil,
        buffers: vec![],
        maximum: 20,
    };
    let mut material = material::load(&asset, &Value::Nil).unwrap();
    material.alpha = alpha;
    Triangle {
        points: [[x, 0., z], [x, 1., z], [x, 0., z + 1.]],
        colors: [[1.; 4]; 3],
        material,
        normals: [[1., 0., 0.]; 3],
        tangents: [[0., 0., 1., 1.]; 3],
        uv: [[0.; 2]; 3],
    }
}
#[test]
fn opaque_mask_and_back_to_front_blend_phases() {
    let input = vec![
        triangle(1., 100., Alpha::Blend),
        triangle(3., 0., Alpha::Mask),
        triangle(2., 0., Alpha::Blend),
        triangle(4., 0., Alpha::Opaque),
    ];
    let opts = crate::json::parse_str(r#"{"eye":[0,0,0],"target":[1,0,0]}"#).unwrap();
    let view = view::View::new(&input, &opts).unwrap();
    let sorted = triangles(input, &view);
    assert_eq!(
        sorted.iter().map(|t| t.points[0][0]).collect::<Vec<_>>(),
        vec![3., 4., 2., 1.]
    );
}
#[test]
fn equal_depth_keeps_original_order() {
    let input = vec![
        triangle(2., 10., Alpha::Blend),
        triangle(2., 0., Alpha::Blend),
    ];
    let opts = crate::json::parse_str(r#"{"eye":[0,0,0],"target":[1,0,0]}"#).unwrap();
    let view = view::View::new(&input, &opts).unwrap();
    let sorted = triangles(input, &view);
    assert_eq!(sorted[0].points[0][2], 10.);
    assert_eq!(sorted[1].points[0][2], 0.);
}
