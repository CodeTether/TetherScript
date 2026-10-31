//! Compute grant boundaries plus opt-in hardware execution on both backends.
#[cfg(feature = "gpu-vulkan")]
#[path = "gpu_compute/grants.rs"]
mod grants;
#[cfg(feature = "gpu-vulkan")]
#[path = "gpu_compute/hardware.rs"]
mod hardware;

#[test]
fn vector_add_is_unavailable_without_a_grant() {
    for interp in [false, true] {
        let mut command = std::process::Command::new(env!("CARGO_BIN_EXE_tetherscript"));
        command.arg("run");
        if interp {
            command.arg("--interp");
        }
        let output = command
            .arg("examples/gpu_vector_add.tether")
            .output()
            .unwrap();
        assert!(!output.status.success());
        assert!(
            String::from_utf8_lossy(&output.stderr).contains("undefined variable `gpu`"),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
}
