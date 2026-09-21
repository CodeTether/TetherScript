# JavaScript hexadecimal-fix release testing

The `fix/js-hex-literals` Forgejo workflow builds a source-snapshot prerelease.
Rust compilation and test execution occur only in Forgejo, not locally.

## Gates

- Rust 1.97.1, formatting, the changed-file size ratchet, and Clippy with warnings denied.
- Lexer/conversion unit tests and the JavaScript evaluator/CLI regressions.
- The full default-feature test inventory through pinned cargo-nextest 0.9.97.
  Each test runs in a fresh process, with two concurrent test processes, no test
  filters, no fail-fast, and a three-minute per-test timeout. Results are retained
  as `release-evidence/nextest.xml`.
- `cargo test --doc` and rustdoc with warnings denied.
- Clippy and CLI regressions with `gpu-vulkan,openssl-tls,tera`, then both release
  executables and the hexadecimal example.
- Source-revision and checksum recording before publication.

Nextest is a CI-only tool, not a crate dependency. Its binary version and archive
SHA-256 are pinned in `scripts/forgejo-nextest.sh`; the core dependency policy is
unchanged. Test/debug symbols are disabled in this resource-bounded job, but
assertions and test cases are not disabled.

## Why process isolation is explicit

The monolithic unit-test process stalled on the native worker. Forgejo run 11
captured its browser thread in Linux `D` state at
`filemap_fault`/`folio_wait_bit_common`, with about 1.39 GB resident. A Kubernetes
retry progressed further, then stalled with Docker reporting about 5.9 GiB for
the job. Individual suspect tests succeeded in fresh processes.

These observations establish a resource/retention problem during monolithic
execution, not a proven Rust deadlock. Running the complete inventory in separate
processes bounds cross-test retention; it does **not** prove that long-lived
browser sessions release all memory correctly. This release does not claim to
fix that underlying retention behavior. A passing isolated suite must not be
reported as a passing monolithic `cargo test` run.

Earlier failed-run logs are retained under `artifacts/js-hex-literals/` and in
Forgejo. The release remains gated; isolated-test failures still prevent publication.
