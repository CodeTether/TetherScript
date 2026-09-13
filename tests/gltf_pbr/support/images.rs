//! Explicit material image resources.
use super::*;
pub fn attach(model: &Value, options: &Value, data: &[u8]) -> Value {
    let Value::List(images) = field(model, "images") else {
        panic!("images")
    };
    let id = images.borrow().len();
    let name = format!("map-{id}.png");
    images.borrow_mut().push(map(vec![("uri", text(&name))]));
    set(&field(options, "images"), &name, bytes(data));
    let Value::List(textures) = field(model, "textures") else {
        panic!("textures")
    };
    let slot = textures.borrow().len();
    textures.borrow_mut().push(map(vec![
        ("source", Value::Int(id as i64)),
        ("sampler", Value::Int(0)),
    ]));
    map(vec![("index", Value::Int(slot as i64))])
}
