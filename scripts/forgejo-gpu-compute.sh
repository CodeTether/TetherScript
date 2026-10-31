#!/usr/bin/env bash
# Compile only in Forgejo; preserve the source identity and every gate's output.
set -euo pipefail
[[ "${GITHUB_ACTIONS:-}" == true ]] || { echo 'Run this build in Forgejo Actions.' >&2; exit 1; }
mkdir -p release-evidence release-artifacts
exec > >(tee release-evidence/gpu-compute.log) 2>&1
test "$(git rev-parse HEAD)" = "$GITHUB_SHA"
git rev-parse HEAD | tee release-artifacts/SOURCE_REVISION
rustc --version
cargo --version
bash check_file_limits.sh HEAD~1
cargo fmt --check
apt-get update -qq
DEBIAN_FRONTEND=noninteractive apt-get install -y -qq glslc spirv-tools libssl-dev pkg-config
bash examples/rebuild_compute_shaders.sh
git diff --exit-code -- src/gpu/compute/shaders/
cargo test --locked --features gpu-vulkan --lib gpu::compute
cargo test --locked --features gpu-vulkan --test gpu_compute --test gpu_capability
cargo clippy --locked -- -D warnings
bash scripts/forgejo-nextest.sh
cargo test --locked --doc
RUSTDOCFLAGS='-D warnings' cargo doc --locked --no-deps
features=gpu-vulkan,openssl-tls,tera
cargo clippy --locked --features "$features" -- -D warnings
cargo nextest run --locked --features "$features" --profile ci
cp target/nextest/ci/junit.xml release-evidence/nextest-gpu.xml
cargo test --locked --features "$features" --doc
RUSTDOCFLAGS='-D warnings' cargo doc --locked --features "$features" --no-deps
cargo build --locked --release --bins --features "$features"
target/release/tetherscript check examples/gpu_vector_add.tether
cp target/release/tetherscript target/release/tetherscript-browser-host release-artifacts/
printf '%s\n' "$features" > release-artifacts/FEATURES
(
  cd release-artifacts
  sha256sum tetherscript tetherscript-browser-host SOURCE_REVISION FEATURES > SHA256SUMS
  tar -czf tetherscript-linux-x86_64.tar.gz tetherscript tetherscript-browser-host SOURCE_REVISION FEATURES SHA256SUMS
  sha256sum tetherscript-linux-x86_64.tar.gz > ARCHIVE_SHA256SUMS
)
cp release-evidence/gpu-compute.log release-artifacts/BUILD_LOG.txt