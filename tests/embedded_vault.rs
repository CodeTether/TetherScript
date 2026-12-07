#![cfg(feature = "openssl-tls")]

#[allow(dead_code)]
mod embedded_reload_support;

use std::fs;
use std::process::Command;

use embedded_reload_support::{build, temp_case, text};

#[test]
fn vault_is_only_visible_to_authority_scripts() {
    assert_eq!(
        run("fn main() { println(global_defined(\"vault\")) }"),
        "false\n"
    );
    assert_eq!(
        run("// tetherscript: authority agent\nfn main() { println(global_defined(\"vault\")) }"),
        "true\n"
    );
}

fn run(source_text: &str) -> String {
    let case = temp_case();
    fs::create_dir_all(&case.dir).unwrap();
    fs::write(&case.source, source_text).unwrap();
    build(&case.source, &case.exe);
    let output = Command::new(&case.exe)
        .current_dir(&case.dir)
        // Hermetic: the in-cluster CI runner exports VAULT_ADDR/VAULT_TOKEN, and a
        // TLS-enabled launcher would bootstrap the default provider from the real
        // Vault (HTTP 403) instead of exercising `global_defined("vault")` alone.
        .env_remove("VAULT_ADDR")
        .env_remove("VAULT_TOKEN")
        .output()
        .unwrap();
    let _ = fs::remove_dir_all(case.dir);
    assert!(output.status.success(), "stderr: {}", text(&output.stderr));
    text(&output.stdout)
}
