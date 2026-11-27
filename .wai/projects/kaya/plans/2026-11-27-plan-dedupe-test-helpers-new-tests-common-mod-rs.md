---
tags: [pipeline-run:tdd-ro5u-2026-11-27-dedupe-test-helpers-single-source-integration-test-helpers, pipeline-step:plan]
---

PLAN dedupe-test-helpers: new tests/common/mod.rs (kaya, kaya_dir, parse_envelope, assert_success_envelope, sha256_hex; allow(dead_code) since suites use subsets). Per suite: delete local copies, mod common + explicit use; impact keeps a 3-line arg-appending wrapper on kaya_dir; status_build_properties keeps its env-pinning wrapper; verification (own binary) includes shared by #[path] and re-exports pub(crate). No test edits — helpers only; full cargo test must stay 36/36 with zero warnings.
