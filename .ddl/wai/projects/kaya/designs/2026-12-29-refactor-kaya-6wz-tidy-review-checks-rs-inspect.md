---
tags: [pipeline-run:tdd-ro5u-2026-12-29-kaya-6wz-checks-battery, pipeline-step:refactor]
---

REFACTOR kaya-6wz (tidy review): checks.rs inspected end-to-end — named constants for all eight vocabularies (verbatim spec lists), focused per-rule functions (adverb/set_member/hidden_action/is_passive/syllables/complex_word), one push helper, one contract sort; the only clippy-forced change was collapsing the back-fill if-let nesting in analysis.rs into an and_then chain. No further churn: compound adverb rule keeps its own fn (suffix+floor+exceptions), BE_VERBS gate stays outside is_passive (cheap-first). Tests stayed green throughout (no edits this step).
