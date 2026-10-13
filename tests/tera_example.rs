#![cfg(feature = "tera")]

use std::process::Command;

fn run_example(path: &str) -> String {
    let output = Command::new(env!("CARGO_BIN_EXE_tetherscript"))
        .args(["run", path])
        .output()
        .expect("example should run");
    assert!(
        output.status.success(),
        "{path} failed:\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8_lossy(&output.stdout).into_owned()
}

#[test]
fn tera_example_matches_golden_output() {
    assert_eq!(
        run_example("examples/tera.tether"),
        include_str!("examples/tera.stdout")
    );
}

#[test]
fn tera_templates_example_matches_golden_output() {
    assert_eq!(
        run_example("examples/tera_templates.tether"),
        include_str!("examples/tera_templates.stdout")
    );
}
