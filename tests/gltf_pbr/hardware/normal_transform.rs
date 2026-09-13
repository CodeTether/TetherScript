//! normal_transform hardware proof.
use super::*;
#[test]
#[ignore = "requires real Vulkan GPU"]
fn inverse_transpose_normals_are_used_for_nonuniform_scale() {
    let model = model();
    let opts = options();
    replace_normals(&model, &opts, [[0.70710677, 0., 0.70710677]; 4]);
    set(&first(field(&model, "nodes")), "scale", json("[2,1,1]"));
    assert_rgb(
        pixel(&call(&model, &opts).unwrap()),
        sample([1.; 3], 0., 1., [0.5, 0., 1.], [0., 0., 1.]),
    );
}
