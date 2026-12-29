---
tags: [pipeline-run:tdd-ro5u-2026-12-29-kaya-h9g-kaya-review-cli-wrapper, pipeline-step:red]
---

RED kaya-h9g: command='cargo test --test review' result: compiles; 5/6 fail for the expected missing wiring (language field absent from envelope; clap exit 2 rejects --language in explicit_language_overrides_detection), review_without_file_is_a_labeled_error keeps passing (1 passed). Reconciliation kept all four existing tests, added language asserts + explicit_language_overrides_detection + envelope_mirrors_report_fields (exact ten-key data set).
