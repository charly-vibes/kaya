---
tags: [pipeline-run:tdd-ro5u-2026-12-29-kaya-d7b-fixes-divergence, pipeline-step:quality-ledger]
---

QUALITY LEDGER kaya-d7b

Changed:
- crates/kaya-review/src/suggestions.rs (new): split-sentence + simplify-word mechanical suggestions, one-directional divergence note.
- crates/kaya-review/src/findings.rs: Suggestion enum + DivergenceNote (real types; as_str wire names).
- crates/kaya-review/src/analysis.rs: review wiring (suggestions + divergence with the whole-prose grade).
- crates/kaya-review/src/lib.rs: exports.
- crates/kaya-review/tests/kaya_review_suggestions.rs (new): 9 tests (spec scenarios + CORR-001 falsifier + tie-order + absence pins).
- openspec/changes/add-review-hierarchy/*: divergence one-directional amendment (spec/design/proposal), scenario number corrections.

Verified:
- cargo test -p kaya-review: suggestions 9/9, checks 10/10, hierarchy 8/8.
- cargo test (root, quiet): 43/43 suites ok.
- cargo clippy -p kaya-review --all-targets --all-features -- -D warnings: 0 errors.
- cargo fmt -p kaya-review -- --check: clean.
- openspec validate add-review-hierarchy --type change --strict: exit 0.

Review:
- RO5U PASS: FIX_FIRST remediated (1 major CORR-001 + 3 minor), falsifier pinned, none remaining.
