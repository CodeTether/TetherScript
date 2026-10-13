# alpha.32 release evidence ledger

Scope: release review, source commit and Forgejo push/publication precede landing-page work.

- static/local: Fixed nested HTTP timeout test module path; applied rustfmt-reported layout; added default request tests, feature-enabled nextest and warnings-as-errors rustdoc to Forgejo script.
- static/local: Vault lookup returned an active token (no credential retained in this ledger). Forgejo repository API returned pull=true, push=false, admin=false for the secret's API identity. Git permissions are separately checked using provisioned Git authentication.
- not-run: Rust compilation, unit/integration/doc tests against pending source revision. Local compilation is prohibited.
- not-run: Release publication, artifact installation and hardware checks against pending source revision.

Local check logs: release-alpha32-format.log and release-alpha32-limits.log.

## Final source review

- static/local: Inline preflight scans `Document.children` and calls the shared collector with each `Node`, avoiding the reported `Document`/`Node` mismatch. Unit coverage includes executable scripts in later document roots and inert scripts/comments/external sources.
- static/local: Script-type classification requires full empty/module keywords; malformed `;charset=utf-8` and `module;bogus` values remain inert. Added unit coverage.
- static/local: Tera selects a collision-free internal entry-point name. Regressions cover includes, inheritance and repeated caller-name collisions.
- static/local: HTTP timeout assertion uses the reader's normalized `read start-line: request I/O timed out` diagnostic.
- static/local: Focused GPU/HTTP/Tera reviewer reported no further concrete findings; runtime behavior is not established by this review.
- not-run: At source-review time these fixes still required Forgejo gates against their delivered commit. Existing successful runs could not establish behavior for uncommitted source.

## Delivered revision and active Forgejo run

- static/local: Source committed and pushed as `3fb0c8e7a1dda1f9bf425e8fd0449ac005e1ba8d` to `release/alpha.32`.
- focused CI-like (in progress): Forgejo run `11533`, repository run index `17`, job `24472`, reports `head_sha=3fb0c8e7a1dda1f9bf425e8fd0449ac005e1ba8d`. Checkout and Rust toolchain setup reported success; the exact-revision build/test step is running. URL: https://forgejo.quantum-forge.io/CodeTether/TetherScript/actions/runs/17
- focused CI-like evidence: Initial job page retained at `artifacts/release-alpha32/run-17.html`. The attempted run-scoped job log route returned HTTP 404 (`job index out of range`), retained at `artifacts/release-alpha32/run-11533-build.log`; this is a log-route diagnostic, not a build failure.
- not-run: Publication and installation still await the exact-revision Forgejo gates; no hardware result is claimed.

## Run 17 recovery

- focused CI-like: Run `11533` / index `17`, job `24472`, failed on two inline-preflight unit assertions. Full log retained at `artifacts/release-alpha32/run-11533-job1-final.log`; the diagnostic is `assertion failed: reject(...export default...).is_err()`.
- static/local: `src/js_syntax_preflight.rs` currently accepts that syntax; the new tests incorrectly assumed it was rejected. Recovery assertions directly inspect collected sources for executable, inert, external and later-root scripts, rather than inventing a new JavaScript syntax restriction.
- static/local: Production preflight still parses HTML, walks each `Document.children` root, and invokes `reject_unsupported_syntax` on the shared collector's output.
- not-run: Recovery-revision compiled tests and publication require another exact-revision Forgejo run. The failed run is retained and is not release proof.

## Recovery revision delivered

- static/local: Recovery revision `f11bd8bf0bcdda06ac68b743737a99e9bda5eb47` committed and pushed to `release/alpha.32`. Formatting, file limits, shell syntax and whitespace checks exited zero before delivery; logs remain under `artifacts/release-alpha32/`.
- focused CI-like (in progress): Run `11534` / repository index `18`, job `24473`, reports `commit_sha=f11bd8bf0bcdda06ac68b743737a99e9bda5eb47`. Checkout reports success; toolchain setup is running. URL: https://forgejo.quantum-forge.io/CodeTether/TetherScript/actions/runs/18
- focused CI-like evidence: `artifacts/release-alpha32/run-11534-latest.json`, `run-11534-jobs-latest.json`, and `run-11534-job1.log` retain initial status and logs. The API source-revision field is `commit_sha`, not `head_sha`.
- not-run: Exact-recovery-revision gates, publication, installation and hardware checks still await this run. The landing page remains paused until release publication.

## Run 18 raw-text recovery

- focused CI-like: Run `11534` / index `18`, job `24473`, failed because the HTML parser retained `</SCRIPT>` in an executable script body. The assertion compared `console.log('ran');</SCRIPT>` with `console.log('ran');`; full evidence remains at `artifacts/release-alpha32/run-11534-job1-final.log` and `run-11534-current.json`.
- static/local: Raw-text parsing now matches script end tags ASCII case-insensitively, as it already did for other raw-text elements. Regression coverage checks uppercase, mixed-case and lowercase end tags, preserves the following paragraph, and expects invalid executable JavaScript to report an error.
- static/local: The existing data-block example now exercises uppercase script opening tags and mixed-case closing tags without changing its expected output.
- not-run: Compilation, tests and publication for this new recovery revision still require another exact-revision Forgejo run.