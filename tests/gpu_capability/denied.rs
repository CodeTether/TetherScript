//! Invalid grants fail before any driver operation.
use std::process::Command;
#[test]
fn malformed_gpu_grants_are_named() {
    for grant in ["-1", "not-an-index"] {
        let output = Command::new(env!("CARGO_BIN_EXE_tetherscript"))
            .args(["run", "--grant-gpu", grant, "examples/hello.tether"])
            .output()
            .unwrap();
        assert!(!output.status.success());
        assert!(String::from_utf8_lossy(&output.stderr).contains("--grant-gpu requires"));
    }
}

#[cfg(not(feature = "gpu-vulkan"))]
#[test]
fn disabled_feature_rejects_grant_instead_of_falling_back() {
    let output = Command::new(env!("CARGO_BIN_EXE_tetherscript"))
        .args(["run", "--grant-gpu", "0", "examples/hello.tether"])
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("--features gpu-vulkan"));
}
