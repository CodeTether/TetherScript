#!/usr/bin/env bash
# Capture a bounded, symbolized unit-suite stall in Forgejo, without logging arguments.
set -euo pipefail
[[ "${GITHUB_ACTIONS:-}" == true ]] || { echo 'Run diagnostics in Forgejo Actions.' >&2; exit 1; }
if ! command -v gdb >/dev/null || ! command -v jq >/dev/null; then
  apt-get update -qq
  DEBIAN_FRONTEND=noninteractive apt-get install -y -qq gdb jq
fi
cargo test --locked --lib --no-run --message-format=json > release-evidence/unit-artifacts.jsonl
binary=$(jq -r 'select(.reason == "compiler-artifact" and .profile.test and .target.kind == ["lib"]) | .executable // empty' release-evidence/unit-artifacts.jsonl | tail -1)
test -x "$binary"
bash scripts/forgejo-browser-watch.sh "$binary" &
watcher=$!
set +e
timeout --signal=TERM --kill-after=30s 300s gdb --batch \
  -ex 'set pagination off' -ex 'set confirm off' -ex 'set print frame-arguments none' \
  -ex 'set debuginfod enabled off' -ex 'set print thread-events off' \
  -ex start \
  -ex 'python open("release-evidence/browser-debuggee.pid", "w").write(str(gdb.selected_inferior().pid))' \
  -ex continue -ex 'info threads' -ex 'thread apply all bt 20' \
  -ex 'python gdb.execute("quit 124" if gdb.selected_inferior().pid else "quit")' \
  --args "$binary" --test-threads=1 --nocapture 2>&1 | tee release-evidence/browser-unit-backtrace.log
status=${PIPESTATUS[0]}
wait "$watcher" || true
set -e
printf 'Browser diagnostic exit status: %s\n' "$status"
cat release-evidence/browser-os-state.log 2>/dev/null || true
exit "$status"
