//! Hardware arithmetic proof is separate from driver-free CI checks.
use std::process::Command;
#[test]
#[ignore = "requires a real Vulkan hardware GPU; run explicitly with --ignored"]
fn vector_add_on_both_backends() {
    for interp in [false, true] {
        let mut command = Command::new(env!("CARGO_BIN_EXE_tetherscript"));
        command.args(["run", "--grant-gpu", "0"]);
        if interp {
            command.arg("--interp");
        }
        let output = command
            .arg("examples/gpu_vector_add.tether")
            .output()
            .unwrap();
        let backend = if interp { "interp" } else { "vm" };
        std::fs::create_dir_all("artifacts").unwrap();
        std::fs::write(
            format!("artifacts/gpu-compute-{backend}.stdout"),
            &output.stdout,
        )
        .unwrap();
        std::fs::write(
            format!("artifacts/gpu-compute-{backend}.stderr"),
            &output.stderr,
        )
        .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(String::from_utf8_lossy(&output.stdout)
            .contains("Vulkan vector addition: 3 + 65 results checked"));
    }
}
