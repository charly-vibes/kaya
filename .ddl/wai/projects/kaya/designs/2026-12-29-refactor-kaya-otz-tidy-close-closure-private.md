---
tags: [pipeline-run:tdd-ro5u-2026-12-29-kaya-otz-hierarchy-core, pipeline-step:refactor]
---

REFACTOR kaya-otz (tidy): close-closure -> private fn push_paragraph (removes the closure-through-mut-refs shape), consolidated crate::analysis paths into the use line (Rank, ari, rank), corrected stale module/function doc comments to the scoped rollup ruling (exact sums when every fragment terminates within its paragraph; shipped whole-prose count otherwise). Verified: cargo test -p kaya-review green, clippy -D warnings clean, fmt clean.
