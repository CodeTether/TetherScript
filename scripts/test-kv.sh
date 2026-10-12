#!/usr/bin/env bash
# Mocked local discovery and exact-token-profile tests. Never contacts real Vault.
set -euo pipefail
cd "$(dirname "$0")/.."
evidence="${1:?evidence directory required}"
export PATH="$PWD/scripts/kv/tests:$PATH" KV_GPU=off VAULT_FORMAT=json
unset KV_PROVIDER_PATH VAULT_MOUNT VAULT_SECRETS_PATH TETHERSCRIPT_PROVIDER TETHERSCRIPT_AGENT_PROVIDER CODETETHER_DEFAULT_MODEL
for backend in vm interp; do
    tetherscript run "--$backend" scripts/kv/selftest.tether > "$evidence/kv-unit-$backend.log" 2>&1
    VAULT_TOKEN=fixture-token-never-real KV_PROVIDER_CONFIG="$(VAULT_TOKEN=fixture-token-never-real tetherscript run "--$backend" scripts/kv/provider.tether)" tetherscript run "--$backend" scripts/kv/tests/check_registry.tether > "$evidence/kv-fields-$backend.log" 2>&1
done
printf '/home\nq\n' | env -u KV_GPU bash ./kv --plain > "$evidence/kv-default-no-gpu.log" 2>&1
grep -q 'you> ' "$evidence/kv-default-no-gpu.log"
grep -q 'GPU: Not enabled' "$evidence/kv-default-no-gpu.log"
grep -q 'Workbench closed.' "$evidence/kv-default-no-gpu.log"
for version in 1 2; do
    printf ':providers\n:provider chatgpt\n:providers\nq\n' | KV_TEST_VERSION="$version" bash ./kv --plain > "$evidence/kv-v$version.log" 2>&1
    grep -q 'chatgpt / oauth (loaded, not contacted)' "$evidence/kv-v$version.log"
    grep -q 'Workbench closed.' "$evidence/kv-v$version.log"
done
bash ./kv --providers > "$evidence/kv-discovery.log" 2>&1
grep -q 'Providers: 4 Skipped: 4' "$evidence/kv-discovery.log"
VAULT_MOUNT=custom VAULT_SECRETS_PATH=agents/providers bash ./kv --providers > "$evidence/kv-prefix.log" 2>&1
KV_PROVIDER_PATH=secret/test/provider bash ./kv --providers > "$evidence/kv-explicit.log" 2>&1
grep -q 'Providers: 1 Skipped: 0' "$evidence/kv-explicit.log"
CODETETHER_DEFAULT_MODEL=chatgpt/fixture-model bash ./kv --providers > "$evidence/kv-selection.log" 2>&1
grep -q '^\* chatgpt oauth openai-codex' "$evidence/kv-selection.log"
if TETHERSCRIPT_PROVIDER=missing bash ./kv --providers > "$evidence/kv-missing.log" 2>&1; then exit 1; fi
for failure in token list read invalid empty; do
    if KV_TEST_FAILURE="$failure" bash ./kv --plain < /dev/null > "$evidence/kv-$failure.log" 2>&1; then
        echo "kv unexpectedly accepted $failure" >&2; exit 1
    fi
    ! grep -q 'CODING WORKBENCH' "$evidence/kv-$failure.log"
done
if [[ "${TEST_GPU:-0}" == 1 ]]; then
    printf '/home\nq\n' | KV_GPU=0 bash ./kv --plain > "$evidence/kv-explicit-gpu.log" 2>&1
    grep -q 'GPU: ' "$evidence/kv-explicit-gpu.log"
    ! grep -q 'GPU: Not enabled' "$evidence/kv-explicit-gpu.log"
fi
! grep -E 'fixture-[a-z-]*never-real|fixture-secret-must-not-leak|fixture.invalid|fixture-ignored-oauth-token|fixture-version|fixture-region' "$evidence"/kv-*.log