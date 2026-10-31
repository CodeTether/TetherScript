//! Module errors and budgets are enforced at the ordinary embedding boundary.
use super::files::Files;
use tetherscript::plugin::PluginHost;
#[test]
fn names_import_cycles_and_missing_exports() {
    let files = Files::new();
    for (source, diagnostic) in [
        ("fn value(", "rate.tether"),
        ("export missing", "export `missing`"),
        ("import \"../main.tether\" as main", "module import cycle"),
    ] {
        files.write("helpers/rate.tether", source);
        let error = PluginHost::new().load_file(files.entry()).err().unwrap();
        assert!(error.to_string().contains(diagnostic), "{error}");
    }
}
#[test]
fn rejects_package_root_escape_and_ownership_errors() {
    let files = Files::new();
    files.write("../outside.tether", "fn value() { 1 }\nexport value");
    files.write("main.tether", "import \"../outside.tether\" as outside");
    let error = PluginHost::new().load_file(files.entry()).err().unwrap();
    assert!(
        error.to_string().contains("escapes package root"),
        "{error}"
    );
    files.write(
        "main.tether",
        "fn quote() { let x = [1]; let y = move x; x }",
    );
    assert!(PluginHost::new().load_file(files.entry()).is_err());
}
#[test]
fn source_only_loading_does_not_gain_ambient_file_access() {
    let result = PluginHost::new().load_source("memory", "import \"./helper.tether\" as h");
    assert!(result
        .err()
        .unwrap()
        .to_string()
        .contains("PluginHost::load_file"));
}
