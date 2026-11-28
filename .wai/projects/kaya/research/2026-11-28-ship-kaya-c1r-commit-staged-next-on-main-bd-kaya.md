---
tags: [pipeline-run:tdd-ro5u-2026-11-28-kaya-c1r-scratch-error-recording-for-feedback-from-last-error, pipeline-step:ship-close]
---

SHIP kaya-c1r: commit staged next on main; bd kaya-c1r closed (P3 feature) and exported to .beads/issues.jsonl; no openspec change maps to this ticket (no tasks to tick). Files: src/main.rs (record_error_scratch + emit/emit_code wiring), tests/cli.rs (+4 scratch tests), tests/common/mod.rs (hermetic XDG_CACHE_HOME pin), tests/status_build_properties.rs (cache pin override outside workspace). Full cargo test 261/0, clippy clean, fmt clean. Not pushed: fleet policy requires explicit authorization.
