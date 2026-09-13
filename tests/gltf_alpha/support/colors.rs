//! Independent vertex-alpha stream for coverage-product checks.
use super::*;
pub fn colors(model: &Value, opts: &Value, alpha: f32) {
    let raw = [1., 1., 1., alpha]
        .repeat(4)
        .into_iter()
        .flat_map(f32::to_le_bytes)
        .collect::<Vec<_>>();
    let Value::List(buffers) = field(model, "buffers") else {
        panic!("buffers")
    };
    let bi = buffers.borrow().len();
    buffers.borrow_mut().push(map(vec![
        ("byteLength", Value::Int(64)),
        ("uri", text("colors.bin")),
    ]));
    set(opts, "buffers", map(vec![("colors.bin", bytes(&raw))]));
    let Value::List(views) = field(model, "bufferViews") else {
        panic!("views")
    };
    let vi = views.borrow().len();
    views.borrow_mut().push(map(vec![
        ("buffer", Value::Int(bi as i64)),
        ("byteLength", Value::Int(64)),
    ]));
    let Value::List(accessors) = field(model, "accessors") else {
        panic!("accessors")
    };
    let ai = accessors.borrow().len();
    accessors.borrow_mut().push(map(vec![
        ("bufferView", Value::Int(vi as i64)),
        ("componentType", Value::Int(5126)),
        ("count", Value::Int(4)),
        ("type", text("VEC4")),
    ]));
    let prim = item(field(&item(field(model, "meshes"), 1), "primitives"), 0);
    set(
        &field(&prim, "attributes"),
        "COLOR_0",
        Value::Int(ai as i64),
    );
}
