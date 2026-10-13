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
- not-run: These source-review fixes still require Forgejo gates against their delivered commit. Existing successful runs cannot establish behavior for uncommitted source.