---
tags: [pipeline-run:tdd-ro5u-2026-12-29-kaya-6wz-checks-battery, pipeline-step:quality-ledger]
---

QUALITY LEDGER kaya-6wz

Changed:
- crates/kaya-review/src/checks.rs (new, 356 ln): check_paragraphs — nine deterministic rules with spec-verbatim vocabularies (8 named consts), edge-trimmed lowercase matching keys, contract sort (paragraph, sentence, word, as_str).
- crates/kaya-review/src/findings.rs: real CheckFinding/CheckKind (as_str wire names; no Ord derive — as_str-lexicographic contract documented).
- crates/kaya-review/src/hierarchy.rs: splitting factored to blank_line_paragraphs (sentence-bearing blocks only — RO5U CORR-001 ruling), paragraphs_with_texts single pass, paragraph_texts, SentenceReport.findings: Vec<usize>.
- crates/kaya-review/src/analysis.rs: review wires findings + back-fill grid; shipped nine-field paths untouched.
- crates/kaya-review/src/lib.rs: checks module + re-exports.
- crates/kaya-review/tests/kaya_review_checks.rs (new): 10 tests (9 spec scenarios + tie-break/apostrophe pin).
- openspec/changes/add-review-hierarchy/specs/kaya-review/spec.md: passive scenario negative example corrected to distance-3 (rule text is contract).

Verified:
- cargo test -p kaya-review: checks 10/10, hierarchy 8/8, analysis 6/6, language 5/5.
- cargo test (root, quiet): 43/43 suites ok.
- cargo clippy -p kaya-review --all-targets --all-features -- -D warnings: clean.
- cargo fmt -p kaya-review -- --check: clean.
- openspec validate add-review-hierarchy --type change --strict: valid.

Review:
- RO5U READY: 0 critical, 1 major fixed at source (CORR-001), 3 minors + 1 low fixed; none remaining (2026-12-29-ro5u-kaya-6wz.md).
