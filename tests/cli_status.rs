//! Keep the documented source version and REPL behavior tied to the real CLI.

use std::io::Write;
use std::process::{Command, Stdio};

#[test]
fn readme_source_version_matches_binary() {
    let output = Command::new(env!("CARGO_BIN_EXE_tetherscript"))
        .arg("--version")
        .output()
        .expect("run version command");
    assert!(output.status.success());
    let version = env!("CARGO_PKG_VERSION");
    assert_eq!(
        String::from_utf8(output.stdout).unwrap().trim(),
        format!("tetherscript {version}")
    );
    assert!(include_str!("../README.md")
        .contains(&format!("The current source version is `{version}`.")));
}

#[test]
fn repl_keeps_bindings_between_lines() {
    let mut child = Command::new(env!("CARGO_BIN_EXE_tetherscript"))
        .arg("repl")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("start REPL");
    child
        .stdin
        .take()
        .unwrap()
        .write_all(b"let answer = 40\nanswer + 2\nquit\n")
        .expect("write REPL input");
    let output = child.wait_with_output().expect("wait for REPL");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(output.stderr.is_empty());
    assert!(String::from_utf8(output.stdout)
        .unwrap()
        .contains(">   42\n"));
}

// No registry or network access is needed for these source-checkout checks.
