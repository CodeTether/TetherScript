//! order hardware coverage.
use super::*;
#[test]
#[ignore = "requires real Vulkan GPU"]
fn transparent_layers_are_sorted_back_to_front() {
    let model = model();
    let opts = options();
    add_panel(
        &model,
        json(
            "{\"alphaMode\":\"BLEND\",\"pbrMetallicRoughness\":{\"baseColorFactor\":[0,1,0,0.5]}}",
        ),
        json("{\"translation\":[0,0,-0.25]}"),
    );
    order(&model, "[1,2,0]");
    let image = call(&model, &opts).unwrap();
    assert_rgb(pixel(&image, 32, 32), [0.5, 0.25, 0.25]);
    order(&model, "[0,2,1]");
    assert_eq!(
        data(&image, "rgba"),
        data(&call(&model, &opts).unwrap(), "rgba")
    );
    std::fs::create_dir_all("artifacts").unwrap();
    std::fs::write("artifacts/gltf-alpha-blend-proof.png", data(&image, "png")).unwrap();
}
