---
tags: [pipeline-run:tdd-ro5u-2026-11-27-add-genesis-fs-hardening-atomic-collision-free-publication-writes, pipeline-step:red]
---

RED add-genesis-fs-hardening: cargo test --lib publication::io::write_atomic_tests::staging_never_uses_the_fixed_tmp_sibling → FAILED (sentinel at <target>.tmp clobbered — pre-change write_atomic renames the fixed sibling over the target, NotFound on read-back).
