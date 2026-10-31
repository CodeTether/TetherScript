//! Frozen source graphs remain usable after files break, including on new workers.
use super::*;
use crate::{plugin::PluginHost, value::Value};
#[test]
fn frozen_graph_is_send_safe_and_never_reopens_dependencies() {
    let nonce = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let root = std::env::temp_dir().join(format!("tether-snapshot-{}-{nonce}", std::process::id()));
    std::fs::create_dir_all(&root).unwrap();
    let entry = root.join("main.tether");
    let helper = root.join("helper.tether");
    std::fs::write(
        &entry,
        "import \"./helper.tether\" as h\nfn quote() { h.value() }",
    )
    .unwrap();
    std::fs::write(&helper, "fn value() { 7 }\nexport value").unwrap();
    let snapshot = ModuleSnapshot::capture(&entry).unwrap();
    std::fs::write(&helper, "fn value(").unwrap();
    assert!(ModuleSnapshot::capture(&entry).is_err());
    std::thread::spawn(move || {
        let host = PluginHost::new();
        let mut plugin = host.load_modules("frozen", &snapshot).unwrap();
        assert_eq!(plugin.call("quote", &[]).unwrap().value, Value::Int(7));
    })
    .join()
    .unwrap();
}
