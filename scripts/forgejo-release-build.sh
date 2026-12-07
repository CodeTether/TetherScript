#!/usr/bin/env bash
# Forgejo-only gates and Linux artifacts for a tetherscript release.
# RELEASE_VERSION is "x.y.z" or the branch name "release/x.y.z".
set -euo pipefail
[[ "${GITHUB_ACTIONS:-}" == true ]] || { echo 'Run this build in Forgejo Actions.' >&2; exit 1; }
version="${RELEASE_VERSION#release/}"
[[ "$version" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || { echo "Invalid release version: '${RELEASE_VERSION:-}'" >&2; exit 1; }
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
# Ratchet every file changed since the last Forgejo-published release.
bash check_file_limits.sh ef4ef0c9a0db0a6d4947d775d10610f588575dd3
cargo fmt --check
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
cargo test --locked --features tera --lib template::
cargo test --locked --features tera --test tera_example
cargo build --locked --release --bins --features "$features"
built=$(target/release/tetherscript --version | tee release-evidence/version.log)
test "$built" = "tetherscript $version"
target/release/tetherscript run examples/browser_script_data_blocks.tether | tee release-evidence/example.log
diff release-evidence/example.log tests/examples/browser_script_data_blocks.stdout
cp target/release/tetherscript target/release/tetherscript-browser-host release-artifacts/
printf '%s\n' "$features" > release-artifacts/FEATURES
cp release-evidence/build.log release-artifacts/BUILD_LOG.txt
archive="tetherscript-$version-linux-x86_64.tar.gz"
(
  cd release-artifacts
  sha256sum tetherscript tetherscript-browser-host SOURCE_REVISION FEATURES > SHA256SUMS
  tar -czf "$archive" tetherscript tetherscript-browser-host SOURCE_REVISION FEATURES SHA256SUMS
  sha256sum "$archive" > ARCHIVE_SHA256SUMS
)
