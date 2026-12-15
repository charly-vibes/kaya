---
tags: [pipeline-run:tdd-ro5u-2026-11-27-add-usage-suggestions-did-you-mean-hints-on-generic-usage-errors, pipeline-step:plan]
---

PLAN add-usage-suggestions: (1) RED tests/cli.rs: statu→hint contains 'Did you mean `kaya status`?'; frobnicate→message equals pre-change clap text (assert contains 'unrecognized' + no 'Did you mean'); check invalid flag still exit 2 + kaya.verification.usage label. (2) GREEN: build CommandRegistry from kaya's subcommand names + top-level flag names in the generic arm of main.rs:369; enrich err.to_string() message only when SuggestionEngine finds a close match; labels/exit codes untouched. (3) cargo test full suite; update only assertions where a hint now fires.
