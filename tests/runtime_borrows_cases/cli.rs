//! The CLI must retain the static fast path and report dynamic borrow conflicts.
use std::process::Command;

#[test]
fn actual_cli_checks_then_rejects_a_dynamic_alias_on_both_backends() {
    let binary = env!("CARGO_BIN_EXE_tetherscript");
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/runtime_borrows_cases/conflict.tether"
    );
    let checked = Command::new(binary).args(["check", path]).output().unwrap();
    assert!(
        checked.status.success(),
        "{}",
        String::from_utf8_lossy(&checked.stderr)
    );
    for interp in [false, true] {
        let mut command = Command::new(binary);
        command.arg("run");
        if interp {
            command.arg("--interp");
        }
        let output = command.arg(path).output().unwrap();
        assert!(!output.status.success());
        assert!(String::from_utf8_lossy(&output.stderr)
            .contains("cannot mutably borrow `alias` while it is already borrowed"));
    }
}

#[test]
fn example_stdout_is_stable_in_the_cli() {
    for args in [vec!["run"], vec!["run", "--interp"]] {
        let output = Command::new(env!("CARGO_BIN_EXE_tetherscript"))
            .args(args)
            .arg("examples/runtime_borrows.tether")
            .output()
            .unwrap();
        assert!(output.status.success());
        assert_eq!(
            String::from_utf8(output.stdout).unwrap(),
            "shared aliases: 3 3\nexclusive scope: 3\nreacquired: 3\n"
        );
    }
}
