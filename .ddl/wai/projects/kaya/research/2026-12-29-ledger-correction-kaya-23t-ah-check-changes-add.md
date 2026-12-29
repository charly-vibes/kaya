---
tags: [pipeline-run:tdd-ro5u-2026-12-29-kaya-23t-kaya-review-language-profiles, pipeline-step:ship-close]
---

LEDGER-CORRECTION kaya-23t: ah check --changes add-review-command exits 1 (18 scenarios structural/no-toml), not exit 0 as earlier recorded — correspondence runners are task 4.1/kaya-5q5 scope; the just-ci gate uses plain 'ah check' on deployed specs (passed). Post-fix gate additions: cargo build --workspace clean; cargo clippy --workspace --all-targets --all-features -D warnings exit 0; root suite cargo test 70/70 green incl. the 4 pre-existing tests/review.rs draft tests; just ci passed end to end (test lint docs validate spec-lint spec-validate impact-gate standard-gate).
