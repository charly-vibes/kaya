---
tags: [pipeline-run:tdd-ro5u-2026-11-27-add-usage-suggestions-did-you-mean-hints-on-generic-usage-errors, pipeline-step:orient]
---

ORIENT add-usage-suggestions: change openspec/changes/add-usage-suggestions — add genesis::suggestions hints to the generic usage arm (main.rs:369 'usage' emit) only; command-scoped arms (check/acknowledge/impact, main.rs:351-366) keep exit codes + label namespaces. Acceptance: 'kaya statu' hints 'Did you mean kaya status?'; 'kaya frobnicate' message unchanged; check invalid flag still exits 2 with kaya.verification.*. Engine precedent: genesis/src/feedback/mod.rs:137-146 (CommandRegistry + SuggestionEngine::suggest_typo + suggestion.message()).
