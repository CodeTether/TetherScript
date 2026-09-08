//! validation regression case.
use super::*;
#[test]
fn uri_resolution_never_reads_the_host_filesystem() {
    let model = fixture();
    let Value::List(buffers) = field(&model, "buffers") else {
        panic!("buffers")
    };
    let Value::Map(buffer) = &buffers.borrow()[0] else {
        panic!("buffer")
    };
    buffer
        .borrow_mut()
        .insert("uri".into(), text("/etc/passwd"));
    assert!(call(encoded(&model), options(64))
        .unwrap_err()
        .contains("no ambient I/O"));
}
