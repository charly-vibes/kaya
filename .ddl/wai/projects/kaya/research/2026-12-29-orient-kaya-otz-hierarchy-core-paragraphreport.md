---
tags: [pipeline-run:tdd-ro5u-2026-12-29-kaya-otz-hierarchy-core, pipeline-step:orient]
---

ORIENT kaya-otz: hierarchy core — ParagraphReport/SentenceReport/FlagStatus/Drivers types; paragraph splitting on blank lines of stripped prose (consecutive collapse; collapsed fence = one empty line = paragraph end); pure rollups (document counts = paragraph sums = sentence sums); level-local grades (shipped formula per level, sentences=1 at sentence level); sentence detail (raw pre-clamp, clamped, 14-word guard tiers, drivers with 4.71/0.5 dominance). ReviewReport gains paragraphs + placeholder findings/suggestions (kaya-6wz/d7b fill). Spec: openspec/changes/add-review-hierarchy/specs/kaya-review/spec.md ADDED requirements Paragraph hierarchy/Sentence detail/Formula drivers. Acceptance: hierarchy tests red (todo!()) then green; shipped analysis/language suites pass-to-pass; zero deps kept.
