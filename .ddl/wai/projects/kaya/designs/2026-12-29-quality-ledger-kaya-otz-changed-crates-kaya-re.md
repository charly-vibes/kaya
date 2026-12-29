---
tags: [pipeline-run:tdd-ro5u-2026-12-29-kaya-otz-hierarchy-core, pipeline-step:quality-ledger]
---

QUALITY LEDGER kaya-otz

Changed:
- crates/kaya-review/src/hierarchy.rs (new): ParagraphReport/SentenceReport/FlagStatus/Drivers/DominantDriver + paragraphs/sentence_report/drivers — blank-line paragraph splitting of the stripped prose, level-local grades, 14-word tier guard, raw/clamped exposure, driver dominance.
- crates/kaya-review/src/findings.rs (new): CheckFinding/Suggestion placeholders (kaya-6wz/d7b seam, deliberate).
- crates/kaya-review/src/analysis.rs: ReviewReport gains paragraphs/findings/suggestions; review wires hierarchy::paragraphs; shipped nine-field whole-prose semantics preserved (scoped rollup ruling).
- crates/kaya-review/src/lib.rs: module declarations + re-exports.
- crates/kaya-review/tests/kaya_review_hierarchy.rs (new): 8 tests incl. the scoped-rollup ruling pin and the tier-rollup pin.
- openspec/changes/add-review-hierarchy/*: spec delta (16 requirements/30 scenarios, driver-arithmetic + sentence_reports corrections) + design (ruling recorded) + tasks.

Verified:
- cargo test -p kaya-review: 8/8 hierarchy green; lib/doc-tests ok.
- cargo test (root, quiet): 43/43 suites ok (pass-to-pass contract incl. kaya_review_analysis 6, kaya_review_language 5, kaya_review_portability 1, review 6).
- cargo clippy -p kaya-review --all-targets --all-features -- -D warnings: clean.
- cargo fmt -p kaya-review -- --check: clean.
- openspec validate add-review-hierarchy --type change --strict: valid (exit 0).

Review:
- RO5U: READY — 0 critical, 0 major, 5 minors, all remediated and re-verified (artifact 2026-12-29-ro5u-kaya-otz.md; fix evidence 2026-12-29-fix-kaya-otz-...). Remaining findings: none.
