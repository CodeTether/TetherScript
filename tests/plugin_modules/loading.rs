//! File loading preserves namespaces, hook calls and explicit authority.
use super::files::Files;
use tetherscript::{
    plugin::{PluginHost, TetherScriptAuthority},
    value::Value,
};
#[test]
fn links_transitive_imports_and_reloads_only_when_host_loads_again() {
    let files = Files::new();
    let host = PluginHost::new();
    let mut old = host.load_file(files.entry()).unwrap();
    assert_eq!(old.call("quote", &[]).unwrap().value, Value::Int(21));
    assert!(!old.has_hook("total"));
    files.rate(8);
    let mut new = host.load_file(files.entry()).unwrap();
    assert_eq!(old.call("quote", &[]).unwrap().value, Value::Int(21));
    assert_eq!(new.call("quote", &[]).unwrap().value, Value::Int(24));
}
#[test]
fn imported_hooks_keep_capabilities_and_audit_events() {
    let files = Files::new();
    files.write(
        "helpers/rate.tether",
        "fn value() { tetherscript.version() }\nexport value",
    );
    files.write(
        "main.tether",
        "import \"./helpers/rate.tether\" as h\nfn quote() { h.value() }",
    );
    let mut denied = PluginHost::new().load_file(files.entry()).unwrap();
    assert!(denied
        .call("quote", &[])
        .unwrap_err()
        .to_string()
        .contains("tetherscript"));
    let mut host = PluginHost::new().with_capability_audit(true);
    host.grant("tetherscript", TetherScriptAuthority::new());
    let mut plugin = host.load_file(files.entry()).unwrap();
    let call = plugin.call("quote", &[]).unwrap();
    assert_eq!(call.audit.len(), 1);
    assert_eq!(call.audit[0].method, "version");
    assert!(call.audit[0].allowed);
}
