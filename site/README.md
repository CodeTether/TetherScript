# tetherscript landing page

Dependency-free HTML, CSS, and JavaScript. Downloadable `.tether` examples are
the source of truth for the interactive examples; JavaScript only enhances the
navigation, example switcher, and clipboard buttons.

## Language tour

The landing page introduces dynamic values and control flow, expression-oriented
functions and closures, ownership and mutable borrows, `Result`/`?`, file-relative
modules, the built-in toolkit, and the CLI/editor workflow. The tour is readable
without JavaScript; only copy buttons require it.

The `syntax`, `functions`, `borrowing`, `errors`, and `modules` examples are
downloadable from `site/examples/`. The modules example also needs
`helpers/math.tether` beside it, preserving that relative path. Run any example
with `tetherscript run site/examples/<name>.tether`. The test suite checks each
on the installed VM and reference interpreter, compares the rendered code and
expected output to the canonical files, and exercises their download/copy links.
`site/js/tour-data.js` contains expected outputs, not duplicate source code.

## Serve locally

From the repository root, with the canonical `tetherscript` command installed:

```sh
tetherscript --version
tetherscript run --grant-fs site site/serve.tether
```

Open <http://localhost:8793/>. The server caches assets at startup: stop and
restart it after changing the site. It binds all interfaces, not just loopback;
use a trusted network or a firewall. Stop it with Ctrl+C.

## Deployed instance

<https://script.codetether.run/> is this same `site/serve.tether` server running
in Kubernetes, built from the repository-root `Dockerfile` and deployed with the
`tetherscript-site/` Helm chart (namespace `tetherscript-site`, two replicas).
The image packages a Forgejo-CI-built runtime; it never compiles Rust. Stage the
verified release into `release-artifacts/` as described in the Dockerfile
header, then from the repository root:

```sh
docker build -t registry.quantum-forge.net/tetherscript/tetherscript-site:<site-rev>-rt-<runtime-rev> .
helm upgrade --install tetherscript-site ./tetherscript-site -n tetherscript-site
```

The hostname is routed by the Cloudflare tunnel `proxmox-cluster`
(`dc7f7221-95ad-4cfb-b679-b3473cef4f1c`) to the chart's Service. The tunnel's
remotely managed ingress configuration is authoritative; the in-cluster
`cloudflared-config` ConfigMap is stale and is not the source of truth.
Evidence and limitations: [VALIDATION.md](VALIDATION.md#deployed-instance-live-deployment).

## Run the examples

```sh
tetherscript check site/examples/hello.tether
tetherscript run site/examples/hello.tether
tetherscript run site/examples/ownership.tether
tetherscript run site/examples/async.tether
(cd site && tetherscript run --grant-fs examples examples/filesystem.tether)
```

Add `--interp` after `run` to exercise the reference interpreter instead of
the default bytecode VM. Expected output appears alongside each example on
the page. The filesystem example needs its explicit grant and working directory.

## Release claims and verification

The source package is now 1.1.0 for release preparation. The site's versioned
1.0.0 download metadata is historical and must not be relabeled as a 1.1.0 build.
The archive/checksum assets are not included in this source checkout; the
download links require separately packaged and verified assets when hosting.
A package-version edit or local build is not proof of a published release.
Only link binary downloads after their release URLs and checksums are verified.
Keep exact-revision Forgejo evidence separate from local browser/smoke checks.

## Repeatable local checks

With the site server running, execute from the repository root:

```sh
node site/tests/run.mjs
```

The test environment needs Playwright and its Chromium browser installed;
these are not site runtime dependencies. To reuse existing installations:

```sh
PLAYWRIGHT_MODULE=/absolute/path/to/playwright/index.mjs \
CHROMIUM_EXECUTABLE=/absolute/path/to/chrome \
node site/tests/run.mjs
```

`LANDING_URL` overrides the default `http://localhost:8793/`.
Each run creates a new directory under `artifacts/landing-page/run-*` and prints
its path; `LANDING_ARTIFACT_DIR` can select an explicit evidence directory.
Reports retain installed-runtime checks and outputs on both backends, HTTP
asset hashes/source comparisons, desktop/mobile/narrow and no-JavaScript screenshots, console
errors, and browser results. The browser report is retained even if startup
fails. Real Chromium checks are labeled **static/local**; injected fetch and
clipboard failures are **mocked local**, not platform or release proof.
`source-report.json` retains the base revision, dirty/untracked site state, and
source hashes; it is not proof that those files were committed or built in CI.
No Rust compilation is needed for site-only changes.

## Handoff and evidence

See [VALIDATION.md](VALIDATION.md) for retained evidence, the hosting command,
and the release limitations. Do not treat site-test results as release approval.