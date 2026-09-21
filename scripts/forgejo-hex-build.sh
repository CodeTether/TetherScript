#!/usr/bin/env bash
# Forgejo-only quality gates and Linux artifacts for the hexadecimal lexer fix.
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
# Include the lexer change, not just the subsequent CI-only commit, in the ratchet.
bash check_file_limits.sh 2177677^
cargo fmt --check
cargo test --locked --lib js::hex_number
cargo test --locked --test js_hex_literals
cargo clippy --locked -- -D warnings
# Diagnose the two browser-host stalls independently before the full serial gate.
timeout 180s cargo test --locked --lib keyboard_type_appends_to_the_focused_element -- --test-threads=1
timeout 180s cargo test --locked --lib traversal_restores_page_script_globals -- --test-threads=1
timeout 20m cargo test --locked -- --test-threads=1
cargo test --locked --doc
RUSTDOCFLAGS='-D warnings' cargo doc --locked --no-deps
features=gpu-vulkan,openssl-tls,tera
cargo clippy --locked --features "$features" -- -D warnings
cargo test --locked --features "$features" --test js_hex_literals
cargo build --locked --release --bins --features "$features"
target/release/tetherscript js examples/js_hex_literals.js | tee release-evidence/example.log
grep -Fx 'hex case matched: 16777216 255' release-evidence/example.log
cp target/release/tetherscript target/release/tetherscript-browser-host release-artifacts/
printf '%s\n' "$features" > release-artifacts/FEATURES
cp release-evidence/build.log release-artifacts/BUILD_LOG.txt
(
  cd release-artifacts
  sha256sum tetherscript tetherscript-browser-host SOURCE_REVISION FEATURES > SHA256SUMS
  tar -czf tetherscript-linux-x86_64.tar.gz tetherscript tetherscript-browser-host SOURCE_REVISION FEATURES SHA256SUMS
  sha256sum tetherscript-linux-x86_64.tar.gz > ARCHIVE_SHA256SUMS
)