//! GPU switches are parsed only as host grants, not as forwarded script data.
use std::process::Command;

#[test]
fn grant_flag_after_separator_is_not_authority() {
    let output = Command::new(env!("CARGO_BIN_EXE_tetherscript"))
        .args(["run", "examples/cli_args.tether", "--", "--grant-gpu", "0"])
        .output()
        .unwrap();
    assert!(output.status.success());
    assert!(String::from_utf8_lossy(&output.stdout).contains("--grant-gpu"));
}

#[cfg(feature = "gpu-vulkan")]
#[test]
fn unused_grants_do_not_require_a_loader_or_device() {
    let output = Command::new(env!("CARGO_BIN_EXE_tetherscript"))
        .args(["run", "--grant-gpu", "99999", "examples/hello.tether"])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[cfg(feature = "gpu-vulkan")]
#[test]
fn duplicate_device_grants_are_rejected() {
    let output = Command::new(env!("CARGO_BIN_EXE_tetherscript"))
        .args([
            "run",
            "--grant-gpu",
            "0",
            "--grant-gpu",
            "1",
            "examples/hello.tether",
        ])
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("--grant-gpu may be supplied only once")
    );
}
