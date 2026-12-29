---
tags: [pipeline-run:tdd-ro5u-2026-12-29-kaya-otz-hierarchy-core, pipeline-step:fix-review]
---

FIX-CONFIRM kaya-otz: all five RO5U minors remediated in place — CLAR-001 (hierarchy.rs wire-name comment -> sentence_reports), CLAR-002 (driver comment 4.71*0.15 = 0.71), CLAR-003 (analysis.rs module header: nine shipped metrics + hierarchy/diagnostics), EDGE-001 (new test unterminated_paragraphs_keep_shipped_count: 3 blocks / 2 whole-prose fragments; letters+words still sum), EDGE-002 (new test tier_counts_roll_up_through_paragraphs: 20x13-letter sentence raw 49.8 grade 50 very-hard; paragraph very_hard 1, document sum 1). Verification after fixes: cargo test -p kaya-review 8/8, root suite 43/43 suites ok, clippy -p kaya-review --all-targets -D warnings clean, fmt clean.
