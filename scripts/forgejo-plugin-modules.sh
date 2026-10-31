#!/usr/bin/env bash
# Forgejo-only gates; retain failures without hiding independent gate results.
set -euo pipefail
[[ "${GITHUB_ACTIONS:-}" == true ]] || { echo 'Run this in Forgejo Actions.' >&2; exit 1; }
mkdir -p release-evidence release-artifacts
exec > >(tee release-evidence/plugin-modules.log) 2>&1
test "$(git rev-parse HEAD)" = "$GITHUB_SHA"
git rev-parse HEAD | tee release-artifacts/SOURCE_REVISION
status=0
gate() {
  local name=$1 result=0
  shift
  "$@" || result=$?
  printf '%s\t%s\n' "$name" "$result" | tee -a release-evidence/gates.tsv
  if (( result != 0 )); then status=1; fi
}
gate limits bash check_file_limits.sh 91f05801a0101a084e2716377b5b23e64c7adb00
gate format cargo fmt --check
gate module-unit cargo test --locked --lib --bin tetherscript modules::snapshot
gate host-unit cargo test --locked --lib plugin::tests
gate embedding cargo test --locked --test plugin_modules
gate actix cargo test --locked --features actix-web --test actix_module_reload --test actix_web_plugin
gate clippy-core cargo clippy --locked -- -D warnings
gate clippy-actix cargo clippy --locked --features actix-web -- -D warnings
gate docs-core cargo test --locked --doc
gate docs-actix cargo test --locked --features actix-web --doc
gate rustdoc env RUSTDOCFLAGS='-D warnings' cargo doc --locked --features actix-web --no-deps
features=actix-web,gpu-vulkan,openssl-tls,tera
gate build cargo build --locked --release --bins --example actix_module_server --features "$features"
gate smoke bash scripts/forgejo-plugin-smoke.sh
gate artifacts bash scripts/forgejo-plugin-artifacts.sh "$features"
gate suite-core bash scripts/forgejo-nextest.sh
gate suite-features cargo nextest run --locked --features "$features" --profile ci
if [[ -f target/nextest/ci/junit.xml ]]; then
  cp target/nextest/ci/junit.xml release-evidence/nextest-features.xml
fi
exit "$status"