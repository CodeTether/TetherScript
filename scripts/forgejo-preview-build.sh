#!/usr/bin/env bash
# Forgejo-only gates and Linux artifacts for the alpha.32 prerelease.
set -euo pipefail
[[ "${GITHUB_ACTIONS:-}" == true ]] || { echo 'Run this build in Forgejo Actions.' >&2; exit 1; }
mkdir -p release-evidence release-artifacts
exec > >(tee release-evidence/build.log) 2>&1
test "$(git rev-parse HEAD)" = "$GITHUB_SHA"
git rev-parse HEAD | tee release-artifacts/SOURCE_REVISION
test "$(uname -m)" = x86_64
rustc --version
cargo --version
if ! command -v jq >/dev/null; then
  apt-get update -qq
  DEBIAN_FRONTEND=noninteractive apt-get install -y -qq jq
fi
# Ratchet every file changed since the installed js-hex-literals release.
bash check_file_limits.sh 1f31040b510302bbe9aa9ebb77f323de65dab6cd
cargo fmt --check
cargo test --locked --lib browser_js::inline_preflight
cargo test --locked --test browser_js_wide_document
cargo test --locked --test browser_js_script_data_blocks
cargo test --locked --lib http_server::connection::request
cargo test --locked --test browser_script_data_blocks_example
cargo test --locked --test browser_selectors_example
cargo clippy --locked -- -D warnings
bash scripts/forgejo-nextest.sh
cargo test --locked --doc
RUSTDOCFLAGS='-D warnings' cargo doc --locked --no-deps
features=gpu-vulkan,openssl-tls,tera
cargo clippy --locked --features "$features" -- -D warnings
cargo test --locked --features "$features" --lib gpu::gltf::environment
cargo test --locked --features "$features" --test gltf_ibl
cargo test --locked --features "$features" --doc
RUSTDOCFLAGS='-D warnings' cargo doc --locked --features "$features" --no-deps
cargo nextest run --locked --features "$features" --profile ci
# The Spotless preview renderer needs multi-template tera_render (4th argument).
cargo test --locked --features tera --lib template::
cargo test --locked --features tera --test tera_example
cargo build --locked --release --bins --features "$features"
target/release/tetherscript --version | tee release-evidence/version.log
target/release/tetherscript run examples/browser_script_data_blocks.tether | tee release-evidence/example.log
diff release-evidence/example.log tests/examples/browser_script_data_blocks.stdout
cp target/release/tetherscript target/release/tetherscript-browser-host release-artifacts/
printf '%s\n' "$features" > release-artifacts/FEATURES
cp release-evidence/build.log release-artifacts/BUILD_LOG.txt
(
  cd release-artifacts
  sha256sum tetherscript tetherscript-browser-host SOURCE_REVISION FEATURES > SHA256SUMS
  tar -czf tetherscript-linux-x86_64.tar.gz tetherscript tetherscript-browser-host SOURCE_REVISION FEATURES SHA256SUMS
  sha256sum tetherscript-linux-x86_64.tar.gz > ARCHIVE_SHA256SUMS
)