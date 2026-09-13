//! Add an explicit floating-point attribute stream to the test asset.
use super::*;
pub fn stream(model: &Value, opts: &Value, name: &str, components: usize, values: Vec<f32>) {
    let count = values.len() / components;
    let raw = values
        .into_iter()
        .flat_map(f32::to_le_bytes)
        .collect::<Vec<_>>();
    let uri = format!("{name}.bin");
    if matches!(field(opts, "buffers"), Value::Nil) {
        set(opts, "buffers", map(vec![]));
    }
    set(&field(opts, "buffers"), &uri, bytes(&raw));
    let Value::List(buffers) = field(model, "buffers") else {
        panic!("buffers")
    };
    let bi = buffers.borrow().len();
    buffers.borrow_mut().push(map(vec![
        ("byteLength", Value::Int(raw.len() as i64)),
        ("uri", text(&uri)),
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
        ("count", Value::Int(count as i64)),
        ("type", text(&format!("VEC{components}"))),
    ]));
    let primitive = first(field(&first(field(model, "meshes")), "primitives"));
    set(
        &field(&primitive, "attributes"),
        name,
        Value::Int(ai as i64),
    );
}
