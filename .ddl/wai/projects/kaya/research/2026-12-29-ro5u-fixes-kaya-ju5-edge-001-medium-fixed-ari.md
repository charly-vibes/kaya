---
tags: [pipeline-run:tdd-ro5u-2026-12-29-kaya-ju5-kaya-review-analysis-core, pipeline-step:fix-review]
---

RO5U-FIXES kaya-ju5: EDGE-001 (MEDIUM) fixed — ari guard extended with letters == 0.0 per the spec SHALL's plain reading (letterless => grade 0), pinned with ari(0.0, 44.0, 1.0) == 0 in short_common_words_document; CLAR-001 (LOW) fixed — strip_markdown doc now states unpaired trailing backtick drops WITH the content after it; extra honesty fix — link-target doc example corrected from [Guia] to [Guia per the ](target) run mechanics (matches behavior and the aligned test). Post-fix verification: cargo test -p kaya-review 10/10; clippy -D warnings clean; fmt clean.
