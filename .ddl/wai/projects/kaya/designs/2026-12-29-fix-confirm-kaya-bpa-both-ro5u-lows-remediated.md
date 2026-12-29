---
tags: [pipeline-run:tdd-ro5u-2026-12-29-kaya-bpa-envelope-v2, pipeline-step:fix-review]
---

FIX-CONFIRM kaya-bpa: both RO5U LOWs remediated — CLAR-001 fourteen count (two doc comments), EDGE-001 CLI-boundary pins (sentence-report full key set as BTreeSet — serde_json sorts keys alphabetically by default; flagged none/clamped false; findings back-reference [0,1] -> negative-indirect/adverb; suggestions ordering: split-sentence last, non-final all simplify-word). One test-arrangement fix: findings binding moved before its use. Verified: review 8/8, root 43/43 ok, clippy -D 0, fmt clean.
