## ADDED Requirements

### Requirement: Impact change-sets read through the shared git plumbing

`kaya impact`'s repository-path reads (staged; range against HEAD) SHALL go
through `genesis::git`'s change-set queries instead of locally shelled
porcelain parsing, with the failure mapping onto the existing
`kaya.impact.*` labels. The git adapter's log format, the ledger patch
read, and every exit code or finding name SHALL NOT change.

#### Scenario: staged_change_set_matches_previous_behavior

- **WHEN** `kaya impact --staged` runs on a repository with staged changes
- **THEN** the reported change-set equals the pre-change behavior and every
  existing kaya-impact scenario passes unmodified

#### Scenario: git_failure_maps_to_existing_labels

- **WHEN** git exits non-zero (for example outside a repository)
- **THEN** the failure envelope keeps the pre-change
  `kaya.impact.*` label and exit code

#### Scenario: adapter_and_patch_read_untouched

- **WHEN** the git adapter captures commit events or
  `git_ledger_event_ids` reads the ledger patch
- **THEN** their behavior is byte-for-byte the pre-change behavior
