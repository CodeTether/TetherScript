//! validation regression case.
use super::*;
#[test]
fn cyclic_scenes_fail_before_gpu_work() {
    let model = fixture();
    let Value::List(nodes) = field(&model, "nodes") else {
        panic!("nodes")
    };
    let Value::Map(node) = &nodes.borrow()[0] else {
        panic!("node")
    };
    node.borrow_mut().insert(
        "children".into(),
        tetherscript::json::parse(&text("[0]")).unwrap(),
    );
    assert!(call(encoded(&model), options(64))
        .unwrap_err()
        .contains("cyclic"));
}
