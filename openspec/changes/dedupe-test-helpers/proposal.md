# Proposal: dedupe-test-helpers

Extract the copy-pasted integration-test helpers into one shared
`tests/common` module. This is a local refactor — it deliberately does NOT
adopt `genesis::fixture`, which is a scratch-environment builder and does
not cover what kaya duplicates.

## Why

The same helpers are re-implemented verbatim across the integration suites:

- `fn kaya(dir)` — the `Command::cargo_bin("kaya")` + `current_dir`
  builder — 7 copies: tests/cli.rs, tests/capture.rs,
  tests/cli_pipeline.rs, tests/explain.rs, tests/impact.rs,
  tests/status_build_properties.rs, tests/test_report_input.rs;
- the envelope helpers `fn parse_envelope(output)` (JSON parse with the
  one-JSON-document panic message), `fn assert_success_envelope(envelope)`
  (the pinned 0.1 wire shape — warnings/hints/meta/error-omission
  assertions that are the net behind the kaya-haz wire contract) and
  `fn sha256_hex(bytes)` (ledger digests) — together 9 files: the seven
  above plus tests/staleness.rs and tests/verification/{common,snapshot}.rs.

The cost is real, not cosmetic: when the wire contract changed shape
(kaya-haz), the pinned-shape assertion lived in `tests/cli.rs` and the
duplicates elsewhere had to be audited by hand. One helper module turns
that audit into a one-file diff and keeps the contract assertions
single-sourced.

## What Changes

- New `tests/common/mod.rs` (or `tests/common.rs`) holding the shared
  helpers; each suite imports instead of redefining.
- `tests/verification/common.rs` — already a shared module for that
  directory — re-exports or delegates to the shared module for the
  overlapping helpers.

## Blast Radius

Tests only. No production code, no envelope, no spec scenario. `cargo test`
is the whole verification.

## Out of Scope

- `genesis::fixture` adoption (its `Fixture` builder targets marker/config
  scaffolding, not assert_cmd envelope helpers).
- Unit-test helpers inside `src/` (`#[cfg(test)]` modules keep their own
  locals — cargo's tests-common story for integration targets does not
  reach into src test modules).
- Renaming or reshaping any helper's API beyond what the extraction
  requires.

## Sequencing

Local test refactor; independent of the genesis adoptions in this batch.
Its spec delta targets the `kaya-cli` capability skeleton created by
`add-usage-suggestions`, so archive that change first (or re-point this
delta if the capability owner changes).
