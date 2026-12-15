---
tags: [pipeline-run:tdd-ro5u-2026-11-27-add-usage-suggestions-did-you-mean-hints-on-generic-usage-errors, pipeline-step:quality-ledger]
---

QUALITY LEDGER add-usage-suggestions: cargo test full 36/36 suites 0 failures; new tests close_typo_gets_the_suite_standard_suggestion + distant_unknown_word_keeps_the_bare_clap_text (tests/cli.rs); regression guard check_usage_error_exits_two green; RO5U zero critical (1 LOW dispositioned keep); openspec validate add-usage-suggestions --strict valid; diff surface: src/main.rs (helper + 1 arm), tests/cli.rs (+2 tests), openspec/changes/add-usage-suggestions/* (spec/design/tasks updates).
