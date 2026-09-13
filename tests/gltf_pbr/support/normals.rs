//! Add a checked FLOAT normal stream to the fixture.
use super::*;
pub fn replace_normals(model: &Value, opts: &Value, values: [[f32; 3]; 4]) {
    let raw = values
        .into_iter()
        .flatten()
        .flat_map(f32::to_le_bytes)
        .collect::<Vec<_>>();
    set(opts, "buffers", map(vec![("normal.bin", bytes(&raw))]));
    let Value::List(buffers) = field(model, "buffers") else {
        panic!("buffers")
    };
    let bi = buffers.borrow().len();
    buffers.borrow_mut().push(map(vec![
        ("byteLength", Value::Int(raw.len() as i64)),
        ("uri", text("normal.bin")),
    ]));
    let Value::List(views) = field(model, "bufferViews") else {
        panic!("views")
    };
    let vi = views.borrow().len();
    views.borrow_mut().push(map(vec![
        ("buffer", Value::Int(bi as i64)),
        ("byteLength", Value::Int(raw.len() as i64)),
    ]));
    let Value::List(accessors) = field(model, "accessors") else {
        panic!("accessors")
    };
    let ai = accessors.borrow().len();
    accessors.borrow_mut().push(map(vec![
        ("bufferView", Value::Int(vi as i64)),
        ("componentType", Value::Int(5126)),
        ("count", Value::Int(4)),
        ("type", text("VEC3")),
    ]));
    let primitive = first(field(&first(field(model, "meshes")), "primitives"));
    set(
        &field(&primitive, "attributes"),
        "NORMAL",
        Value::Int(ai as i64),
    );
}
