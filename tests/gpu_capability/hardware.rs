//! Opt-in real-device proof. Normal CI must not require a GPU or driver.
use std::process::Command;

#[test]
#[ignore = "requires a real Vulkan hardware GPU; run explicitly with --ignored"]
fn gpu_fill_readback_on_both_backends() {
    for interp in [false, true] {
        let mut command = Command::new(env!("CARGO_BIN_EXE_tetherscript"));
        command.args(["run", "--grant-gpu", "0"]);
        if interp {
            command.arg("--interp");
        }
        let output = command.arg("examples/gpu_probe.tether").output().unwrap();
        let backend = if interp { "interp" } else { "vm" };
        std::fs::create_dir_all("artifacts").unwrap();
        std::fs::write(
            format!("artifacts/gpu-hardware-{backend}.stdout"),
            &output.stdout,
        )
        .unwrap();
        std::fs::write(
            format!("artifacts/gpu-hardware-{backend}.stderr"),
            &output.stderr,
        )
        .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        let stdout = String::from_utf8(output.stdout).unwrap();
        assert!(stdout.contains("Backend: vulkan"));
        assert!(stdout.contains("GPU readback verified: 64 bytes"));
        println!("{backend}: {stdout}");
    }
}
