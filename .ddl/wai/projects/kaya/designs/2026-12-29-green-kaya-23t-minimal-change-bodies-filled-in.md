---
tags: [pipeline-run:tdd-ro5u-2026-12-29-kaya-23t-kaya-review-language-profiles, pipeline-step:green]
---

GREEN kaya-23t: minimal change — bodies filled in crates/kaya-review/src/language.rs only: code() en/es, stopwords() verbatim spec sets (en 21, es 20), from_code() match en/es else UnsupportedLanguage{code}, detect() split_whitespace + trim non-alphanumeric edges + to_lowercase + exact contains counting with Spanish-wins-only-on-strictly-greater, label() unsupported-language. Public surface/docs/Display untouched; tests untouched. Correction to RED evidence: root package spec is '-p kaya-vibes' (not -p kaya); cargo check -p kaya-vibes clean with the [workspace] table added. Verified: cargo test -p kaya-review 4/4 pass; clippy -p kaya-review --all-targets --all-features -D warnings clean; cargo fmt applied (one long line in tests/language.rs).
