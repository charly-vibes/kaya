---
tags: [pipeline-run:tdd-ro5u-2026-11-27-add-update-check-release-aware-update-notice, pipeline-step:red]
---

RED add-update-check: tests/update_check.rs with update_notice_offered_when_a_newer_release_is_cached (stderr names 999.0.0), stdout_byte_identical_with_and_without_the_check (CI=1 vs seeded cache), opt_out_via_kaya_update_check_zero (no stderr line). Pre-change all fail: no hook exists (first), and byte-identity holds but stderr assertion fails — the tests pin the contract for the green hook.
