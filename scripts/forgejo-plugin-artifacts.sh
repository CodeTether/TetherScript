#!/usr/bin/env bash
# Keep the runtime pair and example tied to their exact CI source and feature set.
set -euo pipefail
[[ "${GITHUB_ACTIONS:-}" == true ]] || exit 1
test "$(uname -m)" = x86_64
cp target/release/tetherscript target/release/tetherscript-browser-host release-artifacts/
cp target/release/examples/actix_module_server release-artifacts/
printf '%s\n' "$1" > release-artifacts/FEATURES
(
  cd release-artifacts
  sha256sum tetherscript tetherscript-browser-host actix_module_server SOURCE_REVISION FEATURES > SHA256SUMS
  tar -czf plugin-modules-linux-x86_64.tar.gz tetherscript tetherscript-browser-host actix_module_server SOURCE_REVISION FEATURES SHA256SUMS
  sha256sum plugin-modules-linux-x86_64.tar.gz > ARCHIVE_SHA256SUMS
)