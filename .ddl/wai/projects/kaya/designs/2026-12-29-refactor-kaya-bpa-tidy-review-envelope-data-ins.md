---
tags: [pipeline-run:tdd-ro5u-2026-12-29-kaya-bpa-envelope-v2, pipeline-step:refactor]
---

REFACTOR kaya-bpa (tidy review): envelope_data inspected end-to-end — already decomposed into per-type mappers (paragraph_data/sentence_data/finding_data/suggestion_data/divergence option), nine shipped keys inline and byte-identical, wire-name matchers as two small fns. No churn; tests green (8/8), clippy/fmt clean.
