//! Add a panel with its own material while reusing the quad's bounded geometry.
use super::*;
pub fn add_panel(model: &Value, material: Value, node: Value) {
    let Value::List(materials) = field(model, "materials") else {
        panic!("materials")
    };
    let mi = materials.borrow().len();
    materials.borrow_mut().push(material);
    let primitive = map(vec![
        ("attributes", json("{\"POSITION\":0,\"TEXCOORD_0\":1}")),
        ("indices", Value::Int(2)),
        ("material", Value::Int(mi as i64)),
    ]);
    let Value::List(meshes) = field(model, "meshes") else {
        panic!("meshes")
    };
    let mesh = meshes.borrow().len();
    meshes.borrow_mut().push(map(vec![(
        "primitives",
        Value::List(Rc::new(RefCell::new(vec![primitive]))),
    )]));
    set(&node, "mesh", Value::Int(mesh as i64));
    let Value::List(nodes) = field(model, "nodes") else {
        panic!("nodes")
    };
    nodes.borrow_mut().push(node);
}
