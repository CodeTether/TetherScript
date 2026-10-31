#!/usr/bin/env bash
# A real loopback HTTP listener in CI, not a production deployment.
set -euo pipefail
[[ "${GITHUB_ACTIONS:-}" == true ]] || exit 1
root=release-evidence/plugin-smoke
mkdir -p "$root"
cp examples/plugin_modules/*.tether "$root/"
cp "$root/pricing.tether" "$root/pricing-original.txt"
target/release/examples/actix_module_server "$root/controller.tether" > "$root/server.log" 2>&1 &
pid=$!
trap 'kill "$pid" 2>/dev/null || true; wait "$pid" 2>/dev/null || true' EXIT
for attempt in $(seq 1 50); do
  if curl --silent --fail --max-time 2 http://127.0.0.1:18081/quote -o "$root/before.txt"; then break; fi
  sleep 0.1
done
test "$(cat "$root/before.txt")" = 'total: 21'
printf 'fn total(quantity) { quantity * 8 }\nexport total\n' > "$root/pricing-valid.txt"
cp "$root/pricing-valid.txt" "$root/pricing.tether"
curl --silent --show-error --fail --max-time 5 http://127.0.0.1:18081/quote -o "$root/after.txt"
test "$(cat "$root/after.txt")" = 'total: 24'
printf 'fn broken(\n' > "$root/pricing-invalid.txt"
cp "$root/pricing-invalid.txt" "$root/pricing.tether"
curl --silent --show-error --fail --max-time 5 http://127.0.0.1:18081/quote -o "$root/rejected.txt"
test "$(cat "$root/rejected.txt")" = 'total: 24'
cp "$root/pricing-original.txt" "$root/pricing.tether"
curl --silent --show-error --fail --max-time 5 http://127.0.0.1:18081/quote -o "$root/restored.txt"
test "$(cat "$root/restored.txt")" = 'total: 21'
printf 'same-process HTTP reload: 21 -> 24 -> rejected/24 -> restored/21\n'