# Landing-page handoff

## Scope

This page presents portable tools, AI-agent workflows, and the road to 1.0.
It separates the published alpha baseline from local 1.0 preparation and future
native compilation. It does not promise sandbox safety or full alias safety.

## Hosting (static/local)

From the repository root, use the canonical installed command:

```sh
tetherscript run --grant-fs site site/serve.tether
```

Open <http://localhost:8793/>. Restart after edits because assets are cached at
startup. The server listens on all interfaces; use a trusted network or firewall.

## Retained browser evidence (static/local and mocked local)

The report at
[`run-wEVYk7/browser-report.json`](../artifacts/landing-page/run-wEVYk7/browser-report.json)
records eight checks that passed at **static/local** or **mocked local** level,
using Chromium 153.0.8010.12. Its directory
contains the runtime report, HTTP response hashes, console logs, and desktop,
mobile, and narrow screenshots. The report labels fault injection **mocked local**;
ordinary browser, HTTP, and installed-runtime checks are **static/local**.

- [Desktop screenshot](../artifacts/landing-page/run-wEVYk7/desktop.png)
- [Mobile screenshot](../artifacts/landing-page/run-wEVYk7/mobile.png)
- [Narrow screenshot](../artifacts/landing-page/run-wEVYk7/narrow.png)
- [No-JavaScript screenshot](../artifacts/landing-page/run-wEVYk7/no-javascript.png)

The runtime report retains four example syntax checks, the server syntax check,
and eight example executions across the VM and reference interpreter. The HTTP
report compares response bytes with source hashes. These are **static/local**
results against <http://localhost:8793/>, not a publicly deployed website.

Each new run uses its own directory so earlier failures remain available.
See [README.md](README.md#repeatable-local-checks) for the rerun command.

## Release proof (separate from the site suite)

Neither a local version string nor these site checks establishes a public binary
release. The installed command currently identifies itself as 1.0.0, but its
retained build context records a dirty working tree, not a released source
revision. See `artifacts/local-release-1.0.0/build-context.txt` at the repository
root for that **static/local** provenance; do not present it as Forgejo proof.

Public 1.0 downloads remain a separate release deliverable: both executables,
checksums, and successful Forgejo gates must match the delivered source revision.
Keep the landing page's download claims conservative until those artifacts and
their public URLs are independently checked. Historical failing reports and
build manifests must remain available, not be overwritten to imply success.

The **static/local** source-manifest recheck on 2026-10-15 used:

```sh
sha256sum --check --quiet artifacts/local-release-1.0.0/SOURCE_SHA256SUMS
```

It exited 1 with `Cargo.lock: FAILED` and one checksum mismatch. The historical
manifest has not been rewritten. The current tree cannot be claimed as the
exact local build input, even when executable hashes match a retained build.

The retained **focused CI-like** evidence is
[`run-11535-job1-final.log`](../artifacts/release-alpha32/run-11535-job1-final.log),
for source revision `cf1772155f7a79097dab75c160a74a5d68e264b5`. It records
3,669 passing tests and one timeout out of 3,670: the native-browser end-to-end
test timed out at 392.096 seconds, and the release job failed. This is a
historical failed gate, not a fresh Forgejo-status lookup or release approval.

Public 1.0 asset URLs have **not-run** verification in this handoff. Do not link
binary downloads until publication and exact-revision gates are evidenced.