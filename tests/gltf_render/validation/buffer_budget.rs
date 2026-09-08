//! Aggregate allocation bounds are checked before resolving untrusted buffers.
use super::*;

#[test]
fn excessive_buffer_count_is_rejected_before_resolution() {
    let model = fixture();
    let Value::Map(root) = &model else {
        panic!("root")
    };
    let entries = std::iter::repeat_n("{\"byteLength\":0,\"uri\":\"missing.bin\"}", 257)
        .collect::<Vec<_>>()
        .join(",");
    let buffers = tetherscript::json::parse(&text(&format!("[{entries}]"))).unwrap();
    root.borrow_mut().insert("buffers".into(), buffers);
    assert!(call(encoded(&model), options(64))
        .unwrap_err()
        .contains("buffer count"));
}

#[test]
fn combined_declared_size_is_rejected_before_resolving_the_next_buffer() {
    let model = fixture();
    let Value::Map(root) = &model else {
        panic!("root")
    };
    let buffers = tetherscript::json::parse(&text(
        r#"[
        {"byteLength":16777216,"uri":"a.bin"},
        {"byteLength":16777216,"uri":"a.bin"},
        {"byteLength":1,"uri":"not-provided.bin"}
    ]"#,
    ))
    .unwrap();
    root.borrow_mut().insert("buffers".into(), buffers);
    let opts = options(64);
    let Value::Map(fields) = &opts else {
        panic!("options")
    };
    fields.borrow_mut().insert(
        "buffers".into(),
        map(vec![("a.bin", bytes(&vec![0; 16777216]))]),
    );
    assert!(call(encoded(&model), opts)
        .unwrap_err()
        .contains("combined buffers"));
}
