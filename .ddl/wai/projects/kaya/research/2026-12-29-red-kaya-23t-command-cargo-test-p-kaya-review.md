---
tags: [pipeline-run:tdd-ro5u-2026-12-29-kaya-23t-kaya-review-language-profiles, pipeline-step:red]
---

RED kaya-23t: command='cargo test -p kaya-review' result: compiles, 4/4 tests fail with 'not yet implemented' panics at language.rs todo!() stubs (foreign_language_code, spanish_document_forced_en, stopword_contrasted_documents, stopword_sets_are_disjoint) — expected missing behavior, not setup breakage. Root 'cargo check -p kaya' unaffected. Deviation note: pipeline template's ah-scenario-binding instruction names add-core-research-record and is owned by tasks.md 4.1 (ticket kaya-5q5), not this ticket — bindings deferred per the change's own task split.
