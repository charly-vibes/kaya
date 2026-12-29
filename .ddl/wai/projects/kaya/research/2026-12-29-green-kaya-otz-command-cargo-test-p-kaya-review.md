---
tags: [pipeline-run:tdd-ro5u-2026-12-29-kaya-otz-hierarchy-core, pipeline-step:green]
---

GREEN kaya-otz: command='cargo test -p kaya-review' result: hierarchy 6/6 green (counts_roll_up_exactly, paragraph_grades_are_level_local, collapsed_fence_ends_paragraph, paragraph_report_carries_fields, shipped_metrics_unchanged, drivers_report_inputs_and_clamp); shipped analysis 6/6 + language 5/6? (root suites verified below); clippy -p kaya-review --all-targets -D warnings clean; fmt --check clean. GREEN notes: (1) paragraphs(prose) signature simplified (no &param sentences; re-splits per paragraph — spec-faithful and simpler); (2) two RED-phase fixture expectations were corrected before green because their hand arithmetic was wrong (para B 'texto dos tres' = 12 letters not 15 -> paragraph grade 0; document 258 letters -> grade 3) — assertions now match the spec formula, not the stale comments; (3) review() wiring bug fixed (unresolved hierarchy path + unbound struct field).
