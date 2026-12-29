---
tags: [pipeline-run:tdd-ro5u-2026-12-29-kaya-6wz-checks-battery, pipeline-step:fix-review]
---

FIX-CONFIRM kaya-6wz: CORR-001 (major) fixed at the source — blank_line_paragraphs retains only sentence-bearing blocks (terminator-only '...' blocks no longer shift paragraph coordinates; every block IS a paragraph so report/text indices agree by construction) + paragraphs_with_texts single-pass (resolves EXCL-001 double split); CORR-002 word field edge-trimmed at push; EDGE-001 new test ordering_tie_break_and_apostrophe_negation (complex-word < hidden-action by as_str on same word; couldn't. negation trimmed); CLAR-001 Ord derive removed from CheckKind with contract doc. One compile fix: mut binding restored for back-fill; one test path fix (crate:: -> imported CheckFinding). Verified: checks 10/10, hierarchy 8/8, analysis 6/6, language 5/5, root 43/43 ok, clippy -D warnings clean, fmt clean.
