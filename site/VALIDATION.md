# Landing-page handoff

## Scope

This page presents portable tools, AI-agent workflows, and the road to 1.0.
It separates the published alpha baseline from local 1.0 preparation and future
native compilation. It does not promise sandbox safety or full alias safety.

## Expanded language tour evidence (static/local and mocked local)

The 1.1.0 source-preparation rerun exited 0 on 2026-10-31 using the installed
CI-built 1.0.0 runtime. Eight checks passed at **static/local** level and the
injected fetch/race check passed at **mocked local** level. Evidence is retained
in `artifacts/version-1.1.0/site/browser-report.json`, alongside screenshots,
source hashes, and both-backend runtime outputs. This does not establish that a
1.1.0 executable was compiled or published. The versioned 1.0 download metadata
below remains historical; archive/checksum downloads are not in this checkout.
The package/lock/README version contract, JavaScript syntax, shell syntax, file
limits, and diff whitespace were also checked **static/local** before committing.


The language-tour update adds values/control flow, closures, ownership and
mutable borrows, `Result`/`?`, modules, built-in tools, and CLI/editor guidance.
It preserves the existing installation/download work and its provenance caveats.

The **static/local** browser run on 2026-10-16 exited 0, with nine checks
recorded in
[`tour-final-S882wD/browser-report.json`](../artifacts/landing-page/tour-final-S882wD/browser-report.json).
Eight checks passed at **static/local** level: examples on both installed
backends, HTTP/source parity, desktop/mobile/narrow layouts, example clipboard
behavior, the tour with and without JavaScript, and no-JavaScript navigation.
Injected fetch failures and race recovery passed at **mocked local** level.

That directory retains screenshots, console logs, runtime outputs, HTTP hashes,
and the source manifest. It describes the dirty working tree with
`releaseProof: false`; it is not public deployment or Forgejo release evidence.
Non-compiling **static/local** checks are retained in
[`static-checks.log`](../artifacts/landing-page/tour-final-S882wD/static-checks.log).
The rerun uses `LANDING_ARTIFACT_DIR=artifacts/landing-page/tour-final-S882wD`.
The earlier evidence below remains available as the previous handoff record.

## Hosting (static/local)

From the repository root, use the canonical installed command:

```sh
tetherscript run --grant-fs site site/serve.tether
```

Open <http://localhost:8793/>. Restart after edits because assets are cached at
startup. The server listens on all interfaces; use a trusted network or firewall.

The existing server's startup output is retained in
[`server.log`](../artifacts/landing-page/host-ChCyKt/server.log).
The handoff suite independently checks the page and asset HTTP responses against
the source files; it does not substitute a Node development server.

## Deployed instance (live deployment)

<https://script.codetether.run/> was verified on 2026-12-06 at **live deployment**
level: `GET /` returned `200` through Cloudflare (`server: cloudflare`, `cf-ray`
present) with body sha256 prefix `eb3e708829ba44e5`, identical to `site/index.html`
(28,529 bytes); `/README.md`, `/styles/tour.css`, and `/js/tour-data.js` returned
`200`; `/Dockerfile` and an unknown path returned `404`.

- Image: `registry.quantum-forge.net/tetherscript/tetherscript-site:site-7c861f2-rt-ef4ef0c`
  (also tagged `latest`), digest
  `sha256:15b354ae6fadb7664bfc826d7f2205d74fa17d00d505172e90116b9d1e6f22d1`, built
  from the root `Dockerfile` with **no Rust compilation**.
- Runtime: Forgejo release `browser-preview-timeout-ef4ef0c9a0db`
  (`tetherscript 0.1.0-alpha.31`, `SOURCE_REVISION ef4ef0c9a0db0a6d4947d775d10610f588575dd3`,
  features `gpu-vulkan,openssl-tls,tera`). Archive and binary checksums were
  verified against the release `ARCHIVE_SHA256SUMS` and `SHA256SUMS` (**static/local**).
- Site content: `site/` at commit `7c861f2`.
- Kubernetes: namespace `tetherscript-site` (`restricted` pod-security); Deployment
  `tetherscript-site` 2/2 pods Ready (`runAsUser 10001`); Service `tetherscript-site`
  port 80 → container 8793; Helm release `tetherscript-site` from `tetherscript-site/`.
- Cloudflare: zone `codetether.run`; tunnel `proxmox-cluster`
  (`dc7f7221-95ad-4cfb-b679-b3473cef4f1c`), remotely managed configuration version
  44 → 45, repointing `script.codetether.run` from
  `http://codetether-marketing.a2a-server.svc.cluster.local:3000` to
  `http://tetherscript-site.tetherscript-site.svc.cluster.local:80`; the other 51
  rules were identical. The previous rule is retained in Vault
  `kv/cloudflare/script-route-backup` and in `artifacts/site-container/tunnel-config-before.json`.

`helm test` (**live deployment**) passes: the connection test pod (`busybox` wget →
Service) reached `Succeeded` with exit 0, and `helm test --logs` reported `PASS`.
The chart's scaffolded test pod had first been rejected by the namespace's
`restricted` pod-security admission (`allowPrivilegeEscalation != false`), so it
now runs as the numeric `nobody` user with a `RuntimeDefault` seccomp profile, no
capabilities, and resource bounds. Its hook is deleted only before the next run,
because `hook-succeeded` removes the pod before `helm test --logs` can read it.

Not covered: the browser suite has not been pointed at the live URL
(`LANDING_URL=https://script.codetether.run/`). An earlier `tetherscript-site:latest`
image (digest `be60d9bc…`, the generic runtime without `site/`) was replaced and no
longer carries the tag.

## Retained browser evidence (static/local and mocked local)

The report at
[`final-dLsEcu/browser-report.json`](../artifacts/landing-page/final-dLsEcu/browser-report.json)
records eight checks that passed at **static/local** or **mocked local** level,
using Chromium 153.0.8010.12. Its directory
contains the runtime report, HTTP response hashes, console logs, and desktop,
mobile, and narrow screenshots. The report labels fault injection **mocked local**;
ordinary browser, HTTP, and installed-runtime checks are **static/local**.

- [Desktop screenshot](../artifacts/landing-page/final-dLsEcu/desktop.png)
- [Mobile screenshot](../artifacts/landing-page/final-dLsEcu/mobile.png)
- [Narrow screenshot](../artifacts/landing-page/final-dLsEcu/narrow.png)
- [No-JavaScript screenshot](../artifacts/landing-page/final-dLsEcu/no-javascript.png)

The runtime report retains four example syntax checks, the server syntax check,
and eight example executions across the VM and reference interpreter. The HTTP
report compares response bytes with source hashes. These are **static/local**
results against <http://localhost:8793/>, not a publicly deployed website.

That run records the base revision and fingerprints the canonical installed
executable, rather than compiling a test-only runtime. Its
[`source-report.json`](../artifacts/landing-page/final-dLsEcu/source-report.json)
records source hashes and working-tree state with `releaseProof: false`.
The manifest includes this documentation and the test harness; neither dirty
files nor an installed executable establish an exact-revision Forgejo build.

The **static/local** non-compiling checks are retained in
[`static-checks.log`](../artifacts/landing-page/final-dLsEcu/static-checks.log):
`git diff --check`, `node --check` for each site JavaScript/test module, and
`bash check_file_limits.sh`. No Rust build, test, Clippy, or rustdoc gate was
run locally for this site-only handoff.

Each new run uses its own directory so earlier failures remain available.
See [README.md](README.md#repeatable-local-checks) for the rerun command.
This handoff used the following environment-specific invocation:

```sh
LANDING_ARTIFACT_DIR=artifacts/landing-page/final-dLsEcu \
PLAYWRIGHT_MODULE=/home/riley/spotlessbinco-ci-image-tests/node_modules/playwright/index.mjs \
CHROMIUM_EXECUTABLE=/home/riley/.cache/ms-playwright/chromium-1243/chrome-linux64/chrome \
node site/tests/run.mjs
```

## Release proof (separate from the site suite)

Neither a local version string nor these site checks establishes a public binary
release. The historical 1.0.0 package's retained build context records a dirty
working tree, not a released source revision. See
`artifacts/local-release-1.0.0/build-context.txt` at the repository root for that
**static/local** provenance; do not present it as Forgejo proof.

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