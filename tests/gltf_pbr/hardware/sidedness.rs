//! sidedness hardware proof.
use super::*;
#[test]
#[ignore = "requires real Vulkan GPU"]
fn mirrored_instances_and_double_sided_rules_are_correct() {
    let model = model();
    let opts = options();
    set(&opts, "unlit", Value::Bool(true));
    let expected = data(&call(&model, &opts).unwrap(), "rgba");
    set(&first(field(&model, "nodes")), "scale", json("[-1,1,1]"));
    assert_eq!(expected, data(&call(&model, &opts).unwrap(), "rgba"));
    set(
        &first(field(&model, "nodes")),
        "rotation",
        json("[0,1,0,0]"),
    );
    assert!(pixel(&call(&model, &opts).unwrap())[0] < 20);
    set(&material(&model), "doubleSided", Value::Bool(true));
    assert_eq!(pixel(&call(&model, &opts).unwrap()), [255, 255, 255, 255]);
}
