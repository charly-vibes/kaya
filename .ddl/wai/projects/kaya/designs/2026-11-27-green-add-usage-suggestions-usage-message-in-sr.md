---
tags: [pipeline-run:tdd-ro5u-2026-11-27-add-usage-suggestions-did-you-mean-hints-on-generic-usage-errors, pipeline-step:green]
---

GREEN add-usage-suggestions: usage_message() in src/main.rs — extract ContextKind::InvalidSubcommand from the clap error, run genesis SuggestionEngine over Cli::command() subcommand names, replace clap's tip with the suite sentence when it fires, pass clap's raw text through otherwise. Wired only into the generic usage arm (main.rs:374); check/acknowledge/impact arms keep raw clap text. Verified: cargo test full suite 36/36 green; red test close_typo_gets_the_suite_standard_suggestion now passes; check_usage_error_exits_two regression guard still green.
