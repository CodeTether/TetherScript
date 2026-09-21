#!/usr/bin/env bash
# Publish only artifacts built by the preceding successful Forgejo gate step.
set -euo pipefail
[[ "${GITHUB_ACTIONS:-}" == true ]] || { echo 'Run publishing in Forgejo Actions.' >&2; exit 1; }
: "${FORGEJO_TOKEN:?Forgejo job token is required}"
: "${GITHUB_API_URL:?}" "${GITHUB_REPOSITORY:?}" "${GITHUB_SHA:?}"
test "$(cat release-artifacts/SOURCE_REVISION)" = "$GITHUB_SHA"
# An older successful run must not publish after a newer fix was pushed.
latest=$(git ls-remote origin refs/heads/fix/js-hex-literals | cut -f1)
test "$latest" = "$GITHUB_SHA"
(cd release-artifacts && sha256sum --check SHA256SUMS && sha256sum --check ARCHIVE_SHA256SUMS)
api="${GITHUB_API_URL}/repos/${GITHUB_REPOSITORY}"
tag="js-hex-literals-${GITHUB_SHA:0:12}"
request() {
  printf 'header = "Authorization: token %s"\n' "$FORGEJO_TOKEN" |
    curl --config - --fail-with-body --silent --show-error "$@"
}
jq -n --arg tag "$tag" --arg sha "$GITHUB_SHA" \
  '{tag_name:$tag,target_commitish:$sha,name:"JavaScript hexadecimal literal fix",draft:true,prerelease:true,body:("Source: " + $sha + "\n\nRecognizes 0x/0X JavaScript literals, including switch case labels. Includes lexer, conversion, evaluator and CLI regressions. Forgejo gates ran against this exact revision using Rust 1.97.1. The full default-feature test inventory uses cargo-nextest 0.9.97 process isolation; doc tests use cargo test --doc. Monolithic test execution stalled with high memory use; this release does not claim to fix underlying browser memory retention. See docs/js-release-testing.md.\n\nLinux x86_64 artifacts include both tetherscript and its browser-host companion with gpu-vulkan, openssl-tls and tera enabled. This is a source-snapshot prerelease; the package version remains 0.1.0-alpha.31. No claim is made that the entire exterior-quote bundle is compatible.")}' \
  > release-evidence/release-request.json
request -X POST -H 'Content-Type: application/json' --data-binary @release-evidence/release-request.json \
  "$api/releases" > release-evidence/release.json
id=$(jq -er '.id' release-evidence/release.json)
for asset in tetherscript-linux-x86_64.tar.gz ARCHIVE_SHA256SUMS SHA256SUMS SOURCE_REVISION FEATURES BUILD_LOG.txt; do
  request -X POST -F "attachment=@release-artifacts/$asset" \
    "$api/releases/$id/assets?name=$asset" > "release-evidence/upload-$asset.json"
done
request -X PATCH -H 'Content-Type: application/json' --data '{"draft":false}' \
  "$api/releases/$id" > release-evidence/published-release.json
jq -r '.html_url' release-evidence/published-release.json
