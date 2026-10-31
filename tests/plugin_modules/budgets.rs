//! Imported execution retains the host's existing capture and step-budget contract.
use super::files::Files;
use tetherscript::plugin::PluginHost;
#[test]
fn imported_initializers_and_hooks_obey_step_and_output_limits() {
    let files = Files::new();
    files.write(
        "helpers/rate.tether",
        "while true {}\nfn value() { 1 }\nexport value",
    );
    assert!(PluginHost::new()
        .with_step_budget(100)
        .load_file(files.entry())
        .is_err());
    files.write(
        "helpers/rate.tether",
        "fn value() { while true {} }\nexport value",
    );
    let mut plugin = PluginHost::new()
        .with_step_budget(100)
        .load_file(files.entry())
        .unwrap();
    assert!(plugin.call("quote", &[]).is_err());
    files.write(
        "helpers/rate.tether",
        "println(\"abcdefgh\")\nfn value() { println(\"abcdefgh\"); 1 }\nexport value",
    );
    let mut plugin = PluginHost::new()
        .with_output_limit(4)
        .load_file(files.entry())
        .unwrap();
    let expected = "abcd\n[output truncated: exceeded capture limit]\n";
    assert_eq!(plugin.load_stdout(), expected);
    assert_eq!(plugin.call("quote", &[]).unwrap().stdout, expected);
}
