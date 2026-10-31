#!/usr/bin/env bash
# Package the canonical installed 1.0 binaries; never compile or relabel a runtime.
set -euo pipefail
cd "$(dirname "$0")/.."
root=$PWD
evidence="$root/artifacts/local-release-1.0.0"
destination="$root/site/downloads/1.0.0"
runtime=$(realpath "$(command -v tetherscript)")
companion=$(realpath "$(command -v tetherscript-browser-host)")
test "$("$runtime" --version)" = 'tetherscript 1.0.0'
test "$(dirname "$runtime")" = "$(dirname "$companion")"
# Refuse to substitute different installed binaries for the retained build.
for binary in "$runtime" "$companion"; do
    expected=$(awk -v name="$(basename "$binary")" '$2 == name { print $1 }' "$evidence/SHA256SUMS")
    test -n "$expected"
    test "$(sha256sum "$binary" | cut -d ' ' -f 1)" = "$expected"
done
mkdir -p "$destination"
archive=tetherscript-1.0.0-linux-x86_64.tar.gz
test ! -e "$destination/$archive" # Versioned downloads must not be silently overwritten.
tar -czf "$destination/$archive" \
    -C "$(dirname "$runtime")" tetherscript tetherscript-browser-host \
    -C "$root" LICENSE-MIT \
    -C "$root/site" DOWNLOADS.md \
    -C "$destination" BUILD-INFO.json \
    -C "$evidence" SOURCE_REVISION FEATURES SOURCE_SHA256SUMS
(
    cd "$destination"
    sha256sum "$archive" > SHA256SUMS
)
printf 'Packaged %s\n' "$destination/$archive"
# Retain the package identity and canonical input hashes alongside the archive.
{
    printf 'Validation level: static/local\n'
    date -u '+Packaged: %Y-%m-%dT%H:%M:%SZ'
    "$runtime" --version
    sha256sum "$runtime" "$companion"
    cat "$destination/SHA256SUMS"
    tar -tzf "$destination/$archive"
} > "$destination/PACKAGE-EVIDENCE.txt"
cat "$destination/PACKAGE-EVIDENCE.txt"
# SHA256SUMS verifies integrity, not publisher authenticity or Forgejo approval.
# The original build manifest remains untouched; BUILD-INFO records its limits.