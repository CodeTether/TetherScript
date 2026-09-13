//! Equal-depth transparent layers expose accidental transparent depth writes.
use super::{reference::*, support::*};

#[test]
#[ignore = "requires real Vulkan GPU"]
fn blend_does_not_write_depth_and_equal_depth_keeps_source_order() {
    let model = model();
    let opts = options();
    add_panel(
        &model,
        json(
            "{\"alphaMode\":\"BLEND\",\"pbrMetallicRoughness\":{\"baseColorFactor\":[0,1,0,0.5]}}",
        ),
        json("{}"),
    );
    order(&model, "[1,2,0]");
    assert_rgb(
        pixel(&call(&model, &opts).unwrap(), 32, 32),
        [0.25, 0.5, 0.25],
    );
    order(&model, "[2,1,0]");
    assert_rgb(
        pixel(&call(&model, &opts).unwrap(), 32, 32),
        [0.5, 0.25, 0.25],
    );
}
