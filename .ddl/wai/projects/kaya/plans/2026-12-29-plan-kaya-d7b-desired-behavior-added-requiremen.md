---
tags: [pipeline-run:tdd-ro5u-2026-12-29-kaya-d7b-fixes-divergence, pipeline-step:plan]
---

PLAN kaya-d7b: desired behavior = ADDED requirements Split candidate ordering, Split selection and measured effect, Word-candidate suggestions, Document-paragraph divergence note (+ MODIFIED report shape's suggestions/divergence fields). Out of scope: envelope mapping (kaya-bpa). Tests first (crates/kaya-review/tests/kaya_review_suggestions.rs), one test per spec scenario + ordering pin; ALL assertions through review(). GREEN: src/suggestions.rs bodies (suggestions(paragraph_reports, paragraph_texts) + divergence(paragraph_reports)), findings.rs Suggestion/DivergenceNote types (replacing placeholder), review wiring suggestions + divergence. Narrow: cargo test -p kaya-review. Full: root cargo test, clippy -D warnings, fmt. Files: findings.rs, suggestions.rs (new), analysis.rs, lib.rs, tests/kaya_review_suggestions.rs. Commit: work + beads close with sha.
