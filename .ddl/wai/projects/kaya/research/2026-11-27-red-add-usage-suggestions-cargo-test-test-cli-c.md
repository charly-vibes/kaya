---
tags: [pipeline-run:tdd-ro5u-2026-11-27-add-usage-suggestions-did-you-mean-hints-on-generic-usage-errors, pipeline-step:red]
---

RED add-usage-suggestions: cargo test --test cli close_typo_gets_the_suite_standard_suggestion → FAILED (message carries clap's 'tip: a similar subcommand exists' not genesis sentence); distant_unknown_word_keeps_the_bare_clap_text → passes pre-change (bare text has no Did-you-mean) but guards regression.
