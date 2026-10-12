#!/usr/bin/env bash
# No Rust compilation in this test runner. Uses the canonical installed executable.
set -euo pipefail
cd "$(dirname "$0")/.."
evidence="$(mktemp -d "$PWD/artifacts/coding-tui-tests.XXXXXX")"
echo "Evidence retained: $evidence"
for backend in vm interp; do
    tetherscript check examples/coding_tui.tether > "$evidence/check-$backend.log" 2>&1
    tetherscript run "--$backend" examples/coding_tui/selftest.tether > "$evidence/unit-$backend.log" 2>&1
    mkdir "$evidence/agent-$backend"
    tetherscript run "--$backend" --grant-fs "$evidence/agent-$backend" examples/coding_tui/agent_test.tether > "$evidence/agent-$backend.log" 2>&1
    mkdir "$evidence/$backend"
    VAULT_TOKEN=test-only KV_PROVIDER_CONFIG=test-only tetherscript run "--$backend" --grant-fs "$evidence/$backend" examples/coding_tui/io_test.tether > "$evidence/io-$backend.log" 2>&1
    printf ':open examples/hello.tether\n:replace 1 // not saved\n:quit\n:undo\n:quit\n' |
        tetherscript run "--$backend" --grant-fs . examples/coding_tui.tether -- --no-gpu > "$evidence/session-$backend.ansi" 2> "$evidence/session-$backend.stderr"
    grep -q 'UNSAVED' "$evidence/session-$backend.ansi"
    grep -q 'Workbench closed.' "$evidence/session-$backend.ansi"
    test ! -s "$evidence/session-$backend.stderr"
done
bash scripts/test-coding-tui-guided.sh "$evidence"
bash scripts/test-coding-tui-startup.sh "$evidence"
bash scripts/test-kv.sh "$evidence"
if [[ "${TEST_GPU:-0}" == 1 ]]; then
    for backend in vm interp; do
        printf '/home\np\nexamples/gltf_pbr_scene.glb\nq\n' |
            tetherscript run "--$backend" --grant-fs . --grant-gpu "${KV_GPU:-0}" examples/coding_tui.tether > "$evidence/gpu-$backend.ansi" 2> "$evidence/gpu-$backend.stderr"
        grep -q 'vulkan | 3168 triangles' "$evidence/gpu-$backend.ansi"
        grep -q '38;2;' "$evidence/gpu-$backend.ansi"
        test ! -s "$evidence/gpu-$backend.stderr"
    done
fi
for file in examples/coding_tui.tether examples/coding_tui/*.tether examples/coding_tui/tests/*.tether scripts/kv/*.tether; do
    awk 'NF && $1 !~ /^\/\// {n++} END {if(n>50) {print FILENAME ": " n; exit 1}}' "$file"
done
echo 'static/local: coding TUI checks, both backends, I/O and sessions succeeded'
echo 'mocked local: Vault startup contract tests succeeded (no real Vault request)'
[[ "${TEST_GPU:-0}" != 1 ]] || echo 'static/local: real Vulkan hardware preview succeeded on both backends'