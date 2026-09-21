#!/usr/bin/env bash
# Process-isolated full-suite execution, retaining every result in Forgejo evidence.
set -euo pipefail
[[ "${GITHUB_ACTIONS:-}" == true ]] || { echo 'Run tests in Forgejo Actions.' >&2; exit 1; }
version=0.9.97
asset="cargo-nextest-$version-x86_64-unknown-linux-gnu"
base="https://github.com/nextest-rs/nextest/releases/download/cargo-nextest-$version"
mkdir -p release-evidence/tools
curl --fail --location --silent --show-error "$base/$asset.tar.gz" -o "release-evidence/tools/$asset.tar.gz"
curl --fail --location --silent --show-error "$base/$asset.sha256" -o "release-evidence/tools/$asset.sha256"
checksum=$(awk '{print $1}' "release-evidence/tools/$asset.sha256")
[[ "$checksum" =~ ^[[:xdigit:]]{64}$ ]]
[[ "$checksum" == 0f1b196f271b86af42254dd019fc17527410b112742a64b9b1038e264ab69cdc ]]
printf '%s  %s\n' "$checksum" "release-evidence/tools/$asset.tar.gz" | sha256sum --check
mkdir -p "$HOME/.cargo/bin"
tar -xzf "release-evidence/tools/$asset.tar.gz" -C "$HOME/.cargo/bin" cargo-nextest
cargo nextest --version
set +e
timeout 20m cargo nextest run --locked --profile ci
status=$?
set -e
if [[ -f target/nextest/ci/junit.xml ]]; then
  cp target/nextest/ci/junit.xml release-evidence/nextest.xml
fi
exit "$status"