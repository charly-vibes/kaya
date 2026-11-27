---
tags: [pipeline-run:tdd-ro5u-2026-11-27-add-usage-suggestions-did-you-mean-hints-on-generic-usage-errors, pipeline-step:refactor]
---

REFACTOR add-usage-suggestions: none needed — the helper is one function with two branches (extract token → engine → format), no duplication, no dead code; tests went into the existing suites' conventions (tests/cli.rs helpers) rather than new structure.
