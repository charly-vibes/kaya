---
tags: [pipeline-run:tdd-ro5u-2026-11-27-dedupe-test-helpers-single-source-integration-test-helpers, pipeline-step:red]
---

RED dedupe-test-helpers: this is a behavior-neutral extraction — the red state is the pre-change duplication itself, documented by the audit (orient). Baseline pinned before edits: cargo test 36/36 suites 0 failures. Post-change the same command must pass unchanged; helpers change no assertions, fixtures, or expectations.
