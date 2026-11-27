# Design: dedupe-test-helpers

## Context

The helpers duplicated across `tests/*.rs` are small, stable, and
suite-shared; cargo's integration-test model supports one shared module per
tests directory (`tests/common/mod.rs`, imported as `mod common;` in each
suite file — or a single `tests/common.rs` sibling). kaya already uses the
pattern inside `tests/verification/` (`tests/verification/common.rs`).

## Goals / Non-Goals

- Goal: one definition per helper; identical behavior everywhere.
- Non-goal: reshaping helper APIs; adopting genesis::fixture; touching
  `#[cfg(test)]` modules inside src/ (cargo doesn't share integration
  helpers with them — noted honestly in the proposal).

## Decisions

**`tests/common/mod.rs` with per-suite `mod common;`.** The directory form
lets `tests/verification/common.rs` keep its local additions while
delegating the overlapping helpers to the shared module, instead of a
second shared file.

**Extraction is mechanical and verified by the suites themselves.** The
net of the kaya-haz wire contract (assert_success_envelope) moves once;
every suite that asserted the shape now asserts through it. No test's
expectations change — if one does, that's a finding, not a rewrite.

## Risks / Trade-offs

- `mod common;` in every suite file is one extra line per suite; the
  alternative (a build-script-generated include) is heavier machinery for
  the same result.
- A suite relying on a subtle local variation of a helper (e.g. a different
  panic message format) would change behavior if blindly unified — the
  extraction task audits each local copy against the shared one first.

## Migration Plan

1. Create `tests/common/mod.rs` from the tests/cli.rs copies (the
   canonical wire-shape source).
2. Per suite: delete the local copy, add the import, run that suite.
3. Full `cargo test`; no scenario modified.
