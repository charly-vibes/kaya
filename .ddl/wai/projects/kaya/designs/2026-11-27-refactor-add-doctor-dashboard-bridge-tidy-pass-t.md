---
tags: [pipeline-run:tdd-ro5u-2026-11-27-add-doctor-dashboard-bridge-doctor-dashboard-projection, pipeline-step:refactor]
---

REFACTOR add-doctor-dashboard-bridge: tidy pass, tests green. Moved the doctor domain checks + runner + dashboard bridge from bin commands/doctor.rs into kaya::doctor (lib) so fleet tools can register them; bin keeps only the command body + envelope emission. Single-sourced LEDGER_PATH in kaya::ledger (bin re-exports). Extracted the committed-record fixture shared by the staleness and doctor suites to tests/staleness_fixture.rs (staleness.rs loses 448 lines, behavior unchanged: 15/15). No behavior expansion; doctor surface, statuses, and exit contract untouched. Verification: cargo test 39/39 suites ok 0 failed; clippy clean; ah check 0 issues.
