---
tags: [pipeline-run:tdd-ro5u-2026-11-27-add-usage-suggestions-did-you-mean-hints-on-generic-usage-errors, pipeline-step:green]
---

GREEN add-usage-suggestions: usage_message() in src/main.rs (clap ContextKind::InvalidSubcommand → genesis SuggestionEngine over Cli::command() subcommand names; replaces clap tip with suite sentence; bare pass-through otherwise); wired only into the generic usage arm (main.rs:374). cargo test full: 36 suites, 0 failures. Suite threshold 0.6 maps frobnicate→promote (documented in design Risks); xylophone stays bare.
