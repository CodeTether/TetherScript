#!/usr/bin/env bash
# Publish only artifacts built by the preceding successful Forgejo gate step.
# RELEASE_VERSION is "x.y.z" or the branch name "release/x.y.z".
set -euo pipefail
[[ "${GITHUB_ACTIONS:-}" == true ]] || { echo 'Run publishing in Forgejo Actions.' >&2; exit 1; }
: "${FORGEJO_TOKEN:?Forgejo job token is required}"
: "${GITHUB_API_URL:?}" "${GITHUB_REPOSITORY:?}" "${GITHUB_SHA:?}" "${GITHUB_REF:?}"
version="${RELEASE_VERSION#release/}"
[[ "$version" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || { echo "Invalid release version: '${RELEASE_VERSION:-}'" >&2; exit 1; }
test "$(cat release-artifacts/SOURCE_REVISION)" = "$GITHUB_SHA"
test "$(cat release-evidence/version.log)" = "tetherscript $version"
# An older successful run must not publish after a newer commit was pushed.
latest=$(git ls-remote origin "$GITHUB_REF" | cut -f1)
test "$latest" = "$GITHUB_SHA"
(cd release-artifacts && sha256sum --check SHA256SUMS && sha256sum --check ARCHIVE_SHA256SUMS)
api="${GITHUB_API_URL}/repos/${GITHUB_REPOSITORY}"
tag="v$version"
archive="tetherscript-$version-linux-x86_64.tar.gz"
request() {
  printf 'header = "Authorization: token %s"\n' "$FORGEJO_TOKEN" |
    curl --config - --fail-with-body --silent --show-error "$@"
}
jq -n --arg tag "$tag" --arg sha "$GITHUB_SHA" --arg version "$version" \
  '{tag_name:$tag,target_commitish:$sha,name:("tetherscript " + $version),draft:true,prerelease:false,body:("Source: " + $sha + "\n\nForgejo formatting, file limits, Clippy, tests and rustdoc gates ran against this exact revision using Rust 1.97.1. Linux x86_64 artifacts include tetherscript and tetherscript-browser-host with gpu-vulkan, openssl-tls and tera. GPU hardware smoke tests are recorded separately after installation; CI does not claim hardware execution.")}' \
  > release-evidence/release-request.json
request -X POST -H 'Content-Type: application/json' --data-binary @release-evidence/release-request.json \
  "$api/releases" > release-evidence/release.json
id=$(jq -er '.id' release-evidence/release.json)
for asset in "$archive" ARCHIVE_SHA256SUMS SHA256SUMS SOURCE_REVISION FEATURES BUILD_LOG.txt; do
  request -X POST -F "attachment=@release-artifacts/$asset" \
    "$api/releases/$id/assets?name=$asset" > "release-evidence/upload-$asset.json"
done
request -X PATCH -H 'Content-Type: application/json' --data '{"draft":false}' \
  "$api/releases/$id" > release-evidence/published-release.json
jq -r '.html_url' release-evidence/published-release.json
