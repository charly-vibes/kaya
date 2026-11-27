# Tasks: add-doctor-dashboard-bridge

## 1. Red

- [ ] 1.1 Test: `kaya doctor` in a clean ledger repo → ok for
      ledger-integrity and authored-block-staleness, n/a for config
- [ ] 1.2 Test: stale authored block → failing finding naming what
      `kaya check` names; doctor exit ≠ 1
- [ ] 1.3 Test: read-only — snapshot the tree (incl. `.kaya/`) before/after
      and assert byte equality
- [ ] 1.4 Test: `kaya doctor` envelope shape: one JSON object,
      `envelope_kind: "doctor"`

## 2. Green

- [ ] 2.1 Extract check-shaped seams from `cmd_status`'s replay/digest pass
      and the staleness detector behind `kaya check --index` (behavior
      neutral; existing suites stay green)
- [ ] 2.2 Implement `ledger-integrity` and `authored-block-staleness` as
      `DoctorCheck`s over those seams; no auto-fix
- [ ] 2.3 Wire all four `genesis::doctor::standard` battery checks:
      `ci_workflow_check` (.github/workflows), `in_git_repo_check`,
      `config_check`, `managed_blocks_check`; the two kaya does not
      configure (no kaya config file; publication owns the managed-block
      vocabulary) self-report n/a through the battery's honesty rule —
      wired, not skipped
- [ ] 2.4 New `kaya doctor` subcommand + dispatch arm emitting the
      `DoctorReport` envelope
- [ ] 2.5 Register the runner with `genesis::status` via
      `StatusBuilder::register_doctor`
- [ ] 2.6 Full `cargo test` green

## 3. Verify

- [ ] 3.1 `ah check --run-tests`, `openspec validate --strict`, clippy clean
- [ ] 3.2 Confirm the dashboard decision with the human before shipping the
      bridge task (2.5) — the subcommand stands without it
