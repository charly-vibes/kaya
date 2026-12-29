---
tags: [pipeline-run:tdd-ro5u-2026-12-29-kaya-d7b-fixes-divergence, pipeline-step:quality-ledger]
---

QUALITY LEDGER kaya-d7b (research mirror)

Changed: src/suggestions.rs (new: split_candidate_gaps three-tier priority, minimal-max selection with smallest-gap ties via bl.max(br) comparison, strict-improvement emission, SimplifyWord longest-first/first-occurrence with alphanumeric letter counts, one-directional divergence), src/findings.rs (real Suggestion enum SplitSentence/SimplifyWord with as_str wire names + DivergenceNote), src/analysis.rs (review wires suggestions + divergence(grade, ...)), src/lib.rs, tests/kaya_review_suggestions.rs (9 tests incl. CORR-001 falsifier, tie-order pin, absence pins), spec/design/proposal amended (divergence one-directional — reverse arithmetically unreachable; driver + split + word-candidate scenario numbers corrected).

Verified: cargo test -p kaya-review — checks 10/10, hierarchy 8/8, suggestions 9/9; root cargo test 43/43 suites ok; clippy -p kaya-review --all-targets -D warnings: 0 errors; fmt clean; openspec validate add-review-hierarchy --strict exit 0.

Review: RO5U PASS — reviewer FIX_FIRST (1 major CORR-001 selection comparison + 3 minor) all remediated with the falsifier pinned; none remaining (2026-12-29-ro5u-kaya-d7b.md).
