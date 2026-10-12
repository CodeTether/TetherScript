#!/usr/bin/env bash
# Mocked local startup tests. The fake vault checks the EXACT requested argv.
set -euo pipefail
cd "$(dirname "$0")/.."
evidence="${1:?evidence directory required}"
export PATH="$PWD/scripts/kv/tests:$PATH"
export KV_PROVIDER_PATH=secret/test/provider KV_GPU=off
for version in 1 2; do
    printf ':quit\n' | KV_TEST_VERSION="$version" bash ./kv --plain > "$evidence/kv-v$version.log" 2>&1
    grep -q 'Vault configuration loaded (not contacted)' "$evidence/kv-v$version.log"
    grep -q 'Workbench closed.' "$evidence/kv-v$version.log"
done
if [[ "${TEST_GPU:-0}" == 1 ]]; then
    printf 'q\n' | env -u KV_GPU bash ./kv --plain > "$evidence/kv-default-gpu.log" 2>&1
    grep -q 'GPU: ' "$evidence/kv-default-gpu.log"
    ! grep -q 'GPU: Not enabled' "$evidence/kv-default-gpu.log"
    grep -q 'Workbench closed.' "$evidence/kv-default-gpu.log"
fi
for failure in token read invalid; do
    if KV_TEST_FAILURE="$failure" bash ./kv --plain < /dev/null > "$evidence/kv-$failure.log" 2>&1; then
        echo "kv unexpectedly accepted $failure" >&2
        exit 1
    fi
    ! grep -q 'CODING WORKBENCH' "$evidence/kv-$failure.log"
done
if env -u KV_PROVIDER_PATH bash ./kv < /dev/null > "$evidence/kv-no-path.log" 2>&1; then
    echo 'kv unexpectedly accepted a missing provider path' >&2
    exit 1
fi
! grep -E 'fixture-token-never-real|fixture-key-never-real|fixture.invalid|fixture-secret-must-not-leak' "$evidence"/kv-*.log