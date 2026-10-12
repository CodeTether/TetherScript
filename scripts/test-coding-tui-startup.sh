#!/usr/bin/env bash
# Deny missing authorization; never silently turn a GPU-default session into CPU mode.
set -euo pipefail
cd "$(dirname "$0")/.."
evidence="${1:?evidence directory required}"
for backend in vm interp; do
    if tetherscript run "--$backend" --grant-fs . examples/coding_tui.tether < /dev/null > "$evidence/gpu-missing-$backend.log" 2>&1; then
        echo 'Default startup unexpectedly accepted a missing GPU grant' >&2
        exit 1
    fi
    grep -q 'GPU is enabled by default' "$evidence/gpu-missing-$backend.log"
    grep -q -- '--grant-gpu 0' "$evidence/gpu-missing-$backend.log"
    ! grep -q 'CODING WORKBENCH' "$evidence/gpu-missing-$backend.log"
    if tetherscript run "--$backend" --grant-fs . examples/coding_tui.tether -- --gpu --no-gpu < /dev/null > "$evidence/gpu-conflict-$backend.log" 2>&1; then
        echo 'Startup unexpectedly accepted conflicting GPU flags' >&2
        exit 1
    fi
    grep -q 'not both' "$evidence/gpu-conflict-$backend.log"
    printf '/home\nq\n' | tetherscript run "--$backend" --grant-fs . examples/coding_tui.tether -- --no-gpu --plain > "$evidence/gpu-disabled-$backend.log" 2>&1
    grep -q 'GPU: Not enabled' "$evidence/gpu-disabled-$backend.log"
    grep -q 'Workbench closed.' "$evidence/gpu-disabled-$backend.log"
    tetherscript run "--$backend" examples/coding_tui.tether -- --help > "$evidence/gpu-help-$backend.log" 2>&1
    grep -q 'GPU previews default on' "$evidence/gpu-help-$backend.log"
    if [[ "${TEST_GPU:-0}" == 1 ]]; then
        if tetherscript run "--$backend" --grant-fs . --grant-gpu 99999 examples/coding_tui.tether < /dev/null > "$evidence/gpu-unavailable-$backend.log" 2>&1; then
            echo 'Startup unexpectedly accepted an unavailable adapter' >&2
            exit 1
        fi
        ! grep -q 'CODING WORKBENCH' "$evidence/gpu-unavailable-$backend.log"
        printf 'q\n' | tetherscript run "--$backend" --grant-fs . --grant-gpu "${KV_GPU:-0}" examples/coding_tui.tether -- --gpu --plain > "$evidence/gpu-legacy-$backend.log" 2>&1
        grep -q 'Workbench closed.' "$evidence/gpu-legacy-$backend.log"
    fi
done
echo 'static/local: default GPU authorization, explicit opt-out, conflicts and help checks succeeded'