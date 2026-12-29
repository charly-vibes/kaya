---
tags: [pipeline-run:tdd-ro5u-2026-12-29-kaya-bpa-envelope-v2, pipeline-step:ro5u-review]
---

QUALITY LEDGER kaya-bpa

Changed:
- src/commands/review.rs: envelope_data extended — paragraphs/findings/suggestions/divergence mapped through per-type mappers; wire-name matchers for flagged/dominant; nine shipped keys byte-identical; envelope_kind review.
- tests/review.rs: envelope_mirrors_extended_fields (14-key set both docs), hierarchy_fields_carry_deterministic_shapes (shapes + ordering + back-reference pins), envelope_mirrors_report_fields re-pinned to the 14-key set (deliberate contract change per author direction).

Verified:
- cargo test --test review: 8/8.
- cargo test (root, quiet): 43/43 suites ok.
- cargo clippy --all-targets --all-features -- -D warnings: 0 errors.
- cargo fmt -- --check: clean.

Review:
- RO5U PASS: 0 critical/high, 2 LOW fixed (fourteen count; CLI-boundary key-set/ordering/back-reference pins), none remaining (2026-12-29-ro5u-kaya-bpa.md).
