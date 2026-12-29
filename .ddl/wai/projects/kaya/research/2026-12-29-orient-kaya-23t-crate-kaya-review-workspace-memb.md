---
tags: [pipeline-run:tdd-ro5u-2026-12-29-kaya-23t-kaya-review-language-profiles, pipeline-step:orient]
---

ORIENT kaya-23t: crate kaya-review (workspace member, zero deps, lib only): Language English/Spanish with spec-pinned disjoint stopword profiles (en 21 words, es 20, verbatim in openspec/changes/add-review-command/specs/kaya-review/spec.md), Language::detect = stopword scoring (tokens trimmed of non-alphanumeric edges + Unicode-lowercased, exact match, higher count wins, tie/zero -> en), from_code explicit override, unsupported-language labeled refusal naming the code. Acceptance (testable): cargo test -p kaya-review — es-heavy->es, en-heavy->en, tie->en, zero-signal->en, explicit override wins, from_code(fr) refuses naming fr, zero [dependencies]. Boundary: kaya-ju5 owns analysis core, kaya-h9g owns CLI wiring — not this ticket. HEAD 8d22bb2 clean; mono draft already committed as 4ef4db1.
