---
tags: [pipeline-run:tdd-ro5u-2026-12-29-kaya-23t-kaya-review-language-profiles, pipeline-step:fix-review]
---

RO5U-FIXES kaya-23t: CLAR-001 fixed — dropped stale '(GREEN phase implements)' from detect doc comment (language.rs). CLAR-002 fixed — test renamed spanish_document_forced_en -> codes_parse_to_profiles with doc reworded to the body's actual claim (code parsing); auto-detect override wiring stays owned by kaya-h9g's --language tests (task 1.3) and ju5 will pin the spec-named override fixture with real resolution semantics. EXCL-001 (data-driven detect) deferred: reviewer's own guidance — two-profile form is honest minimal GREEN; revisit when a third profile lands. Post-fix verification: cargo test -p kaya-review 4/4 pass; clippy -p kaya-review --all-targets --all-features -D warnings clean; fmt clean.
