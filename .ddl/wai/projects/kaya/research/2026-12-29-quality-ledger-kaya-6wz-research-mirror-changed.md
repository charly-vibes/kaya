---
tags: [pipeline-run:tdd-ro5u-2026-12-29-kaya-6wz-checks-battery, pipeline-step:quality-ledger]
---

QUALITY LEDGER kaya-6wz (research mirror): changed = checks.rs (new: nine rules + vocab consts + contract sort), findings.rs (real CheckFinding/CheckKind, no Ord), hierarchy.rs (sentence-bearing blocks, paragraphs_with_texts, SentenceReport.findings), analysis.rs (wiring + back-fill), lib.rs, tests/kaya_review_checks.rs (10 tests), spec passive scenario amendment. Verified = checks 10/10, hierarchy 8/8, root 43/43 ok, clippy/fmt clean, openspec strict valid. Review = RO5U READY, 0 critical, CORR-001 major fixed at source, none remaining.
