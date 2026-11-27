# Design: add-doctor-dashboard-bridge

## Context

`genesis::doctor` provides `DoctorCheck`/`DoctorRunner`/`DoctorReport` and
(experimental) a `standard` battery: `config_check(path)`,
`in_git_repo_check()`, `managed_blocks_check(names)`, `ci_workflow_check(path)`
— each n/a-honest when unconfigured. `genesis::status::bridge.rs` turns a
`DoctorRunner` into a dashboard contributor. Nine tools already ship this;
kaya never has, and the fleet plan deliberately scoped kaya to
envelope+cli+feedback — so this proposal is an explicit product decision,
not a plan mandate.

## Goals / Non-Goals

- Goal: fleet-comparable doctor output + dashboard visibility, with kaya's
  domain checks wrapped (not forked).
- Non-goal: replacing `kaya status` / `kaya check` / publication
  managed-block enforcement — the doctor composes them.
- Non-goal: `--fix` for any kaya-domain check (kaya-verification's read-only
  invariant outranks the doctor framework's auto-fix convenience).

## Decisions

**Domain checks implement `DoctorCheck` by calling the existing command
logic.** `ledger-integrity` reuses the replay/digest pass behind
`commands::status::cmd_status` (refactored to expose a check-shaped entry
that returns findings instead of an envelope — the command's own path
stays); `authored-block-staleness` reuses `kaya check --index`'s staleness
detector via the same refactor seam. No verification logic is duplicated.
A missing `.kaya/ledger.jsonl` is a **failing** ledger-integrity finding
that names `kaya init` — an unconfigured check is n/a, but a missing
ledger is a broken precondition, not an absent feature.

**Battery checks come from `genesis::doctor::standard` where applicable.**
`ci_workflow_check` over `.github/workflows/` (verified present:
ci.yml, docs.yml, record.yml); `in_git_repo_check` plain;
`config_check` is not configured (kaya has no config file) and therefore
reports n/a by the battery's honesty rule; `managed_blocks_check` is not
configured — kaya's managed-block state is publication's own vocabulary and
already enforced at build time, so the generic check would lie by omission.

**Exit contract = doctor's, not `kaya check`'s.** The doctor reports
findings with its own summary/exit semantics; a failing staleness finding
must not inherit check's exit 1 (spec scenario pins this).

**Status registration is part of the change.** A doctor without the
`register_doctor` bridge would satisfy the CLI but leave the dashboard gap —
the reason this proposal exists — open.

## Risks / Trade-offs

- The refactor to expose check-shaped entry points touches
  `commands/status.rs` and `commands/publication.rs` seams — behavior
  neutral, guarded by the existing suites.
- Standard battery serialization gains a result state (add-standard-doctor-
  checks states this) — kaya's doctor output is new, so no consumer breaks.
- If the dashboard decision lands negative, the doctor subcommand still
  stands alone; the bridge task can be dropped without rework.

## Migration Plan

1. Red: doctor envelope scenarios (healthy / stale / n-a / read-only).
2. Green: extract check-shaped seams; implement checks; wire
   `genesis::doctor::standard` battery; register bridge.
3. Verify: full `cargo test`, `ah check --run-tests`, strict validate.
