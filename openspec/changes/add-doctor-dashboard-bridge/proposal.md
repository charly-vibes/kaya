# Proposal: add-doctor-dashboard-bridge

Make kaya observable by the fleet's cross-tool health surfaces by shipping a
`kaya doctor` subcommand on `genesis::doctor`, composed with the standard
check battery and registered into `genesis::status` via
`StatusBuilder::register_doctor`.

## Why

Nine fleet tools ship a doctor through `genesis::doctor` (wai, dont,
dulce-de-leche, vampiro, pretender, espectacular, specodelic, whisper,
gently — genesis's add-standard-doctor-checks proposal), and the fleet's
`status` dashboard surfaces a `DoctorRunner` through
`genesis::status::bridge.rs` (StatusContributor). Kaya is invisible there:
it ships no doctor, so `ddl status`-class dashboards and doctor-report
comparisons cannot see it.

Kaya already performs its domain-health work, but under other names and at
higher fidelity than a generic doctor battery: `kaya status` verifies replay
integrity and the ledger digest; `kaya check` enforces authored-block
staleness (it is this repository's `record-verify-staged` gate);
publication's build/publish enforce managed-block state on every write.
A doctor would NOT replace these — it wraps them into the standard
comparable shape.

This change is contingent on a product decision: whether kaya should be a
first-class citizen of the fleet dashboard. The plan
(add-fleet-adoption-plan) never asked kaya for a doctor because kaya never
had one; this proposal exists so that decision is explicit.

## What Changes

- New `kaya doctor` subcommand returning the standard doctor report in the
  usual envelope (`envelope_kind: "doctor"`, exit per the doctor contract).
- Checks (each reported `not-applicable` when unconfigured, per the standard
  battery's honesty rule):
  - `ledger-integrity` — wraps `kaya status`'s replay + digest verification
    against the default ledger path;
  - `authored-block-staleness` — wraps `kaya check --index`'s staleness
    pass read-only;
  - `ci-workflow` — the standard battery's check over `.github/workflows/`;
  - `in-git-repo`, `config` — standard battery checks (config: not
    applicable today; kaya has no config file).
- `--fix` is NOT offered for domain checks: ledger and staleness checks are
  read-only (the kaya-verification capability requires verification to
  create, modify, and delete nothing); only battery-standard checks with a
  genesis auto-fix participate.
- Dashboard registration so fleet `status` surfaces kaya's doctor summary.

## Blast Radius

Additive: a new subcommand, no existing envelope, exit code, or dispatch
changes. The generic usage surface gains one command name (feeding
add-usage-suggestions' registry).

## Out of Scope

- `--fix` for ledger/staleness checks (would violate kaya-verification's
  read-only invariant).
- A config file or any new persisted state for kaya.
- Changing `kaya check` or `kaya status` behavior; the doctor wraps them,
  it does not fork their logic.

## Sequencing

Spec delta targets the `kaya-cli` capability skeleton created by
`add-usage-suggestions` — apply that change first. Task 3.2 (the
`register_doctor` dashboard bridge) additionally gates on the product
decision; the subcommand itself is independent of the batch otherwise.
