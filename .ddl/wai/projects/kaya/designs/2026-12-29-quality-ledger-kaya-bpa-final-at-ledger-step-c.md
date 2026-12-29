---
tags: [pipeline-run:tdd-ro5u-2026-12-29-kaya-bpa-envelope-v2, pipeline-step:quality-ledger]
---

QUALITY LEDGER kaya-bpa (final, at ledger step)

Changed:
- src/commands/review.rs: envelope_data extended with paragraphs/findings/suggestions/divergence through per-type mappers (paragraph_data/sentence_data/finding_data/suggestion_data); flagged/dominant wire-name matchers in the wrapper; nine shipped keys byte-identical; envelope_kind review; divergence None -> null.
- tests/review.rs: envelope_mirrors_extended_fields + hierarchy_fields_carry_deterministic_shapes (new), envelope_mirrors_report_fields re-pinned to the 14-key set (deliberate breaking change per author direction; changelog lands with kaya-grk).

Verified:
- cargo test --test review: 8/8.
- cargo test (root, quiet): 43/43 suites ok.
- cargo clippy --all-targets --all-features -- -D warnings: 0 errors.
- cargo fmt -- --check: clean.
- Frozen crate: git diff touches only the two files above.

Review:
- RO5U PASS: 0 critical/high; 2 LOW remediated (fourteen count; CLI-boundary key-set/ordering/back-reference pins); none remaining (2026-12-29-ro5u-kaya-bpa.md).
