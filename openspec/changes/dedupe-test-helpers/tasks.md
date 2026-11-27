# Tasks: dedupe-test-helpers

## 1. Prepare

- [x] 1.1 Diff each suite's local helper copies against tests/cli.rs's
      versions; list any behavioral variation (panic text, builder flags)
      as an explicit decision before unifying

## 2. Extract

- [x] 2.1 Create `tests/common/mod.rs` with `kaya`, `parse_envelope`,
      `assert_success_envelope`, `sha256_hex` (canonical: tests/cli.rs)
- [x] 2.2 Per suite: remove the local copy, add `mod common;`, import and
      use the shared helpers; run that suite before moving on
- [x] 2.3 `tests/verification/common.rs`: delegate overlapping helpers to
      the shared module, keep its local additions

## 3. Verify

- [x] 3.1 Full `cargo test` green with zero modified scenarios
- [x] 3.2 Grep audit: no local definitions of the shared helpers remain
      outside tests/common
