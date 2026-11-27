## ADDED Requirements

### Requirement: Doctor reports fleet-standard health without mutating

`kaya doctor` SHALL print one envelope (`envelope_kind: "doctor"`) carrying
the standard doctor report, SHALL be read-only over the repository and
ledger (it creates, modifies, and deletes nothing), and SHALL report every
unconfigured standard check as `not-applicable` rather than healthy. Domain
checks SHALL wrap kaya's existing verification logic (ledger replay/digest
integrity; authored-block staleness under `--index`) instead of re-deriving
it, and SHALL NOT offer auto-fix.

#### Scenario: healthy_ledger_reports_ok

- **WHEN** `kaya doctor` runs in a repository whose ledger replays cleanly
  and has no stale authored blocks
- **THEN** the ledger-integrity and authored-block-staleness checks report
  ok and the envelope's summary says so

#### Scenario: stale_authored_block_reports_failing_not_broken

- **WHEN** `kaya doctor` runs with a stale authored block under
  `--fail-on-stale-authored` semantics
- **THEN** the authored-block-staleness check reports failing with the same
  finding names `kaya check` produces, and the process still exits per the
  doctor contract (not `kaya check`'s exit 1)

#### Scenario: unconfigured_checks_report_not_applicable

- **WHEN** `kaya doctor` runs in a repository without a kaya config file
- **THEN** the config check reports not-applicable (never healthy)

#### Scenario: missing_ledger_is_a_failing_finding

- **WHEN** `kaya doctor` runs in a directory with no `.kaya/ledger.jsonl`
- **THEN** ledger-integrity reports a failing finding that names
  `kaya init` (not `not-applicable`)

#### Scenario: doctor_is_read_only

- **WHEN** `kaya doctor` runs in any repository
- **THEN** no file under the repository, including `.kaya/`, changes

#### Scenario: doctor_summary_is_dashboard_visible

- **WHEN** the fleet status dashboard runs its kaya contributor
- **THEN** kaya's doctor summary appears per genesis's
  `StatusBuilder::register_doctor` bridge
