//! Grant boundaries do not require a Vulkan loader or attached GPU.
use std::process::Command;

#[test]
fn gpu_is_undefined_without_an_explicit_grant() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/examples/gpu_probe.tether");
    for flags in [
        vec!["run"],
        vec!["run", "--interp"],
        vec![
            "run",
            "--access-mode",
            "full",
            "--grant-provider",
            "http://127.0.0.1:9",
        ],
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_tetherscript"))
            .args(flags)
            .arg(path)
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

#[cfg(feature = "gpu-vulkan")]
#[path = "gpu_capability/grants.rs"]
mod grants;
#[cfg(feature = "gpu-vulkan")]
#[path = "gpu_capability/hardware.rs"]
mod hardware;

#[path = "gpu_capability/cli.rs"]
mod cli;
#[path = "gpu_capability/denied.rs"]
mod denied;
