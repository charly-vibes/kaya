---
tags: [pipeline-run:tdd-ro5u-2026-12-29-kaya-5q5-review-bindings-and-docs, pipeline-step:plan]
---

PLAN kaya-5q5: desired behavior = tasks 4.1-4.3 — 18 scenario runners bound under .espectacular/changes/add-review-command/kaya-review/ (canonical slugs from ah check output), README command row + wasm-portable note, CHANGELOG Unreleased Added, ah check --changes correspondence green (kaya-review findings 0 with --run-tests), just lint && just test green. Out of scope: PR merge + openspec archive (HITL/push-gated per ticket note); add-style-checks tickets. Tests: two runner-target pins added (manifest_declares_zero_dependencies, headings_emphasis_tables_and_html_count_as_prose) — characterization pins, pass at birth. Files: .espectacular/changes/add-review-command/**, crates tests moved to tests/kaya_review_*.rs (root package = runner scope), README.md, CHANGELOG.md, openspec tasks.md. Commit: work commit then beads close with sha.
