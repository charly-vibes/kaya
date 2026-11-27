## ADDED Requirements

### Requirement: Update notifications never touch stdout

kaya MAY check crates.io for a newer kaya-vibes release at startup through
`genesis::update_check` (feature `update-check`) under its contract:
fail-silent, cached-passive (7-day TTL), CI-aware, and opt-out. Any
notification SHALL go to stderr as one line and SHALL NOT appear in the
stdout envelope, SHALL NOT change any exit code, and SHALL NOT delay a
command beyond the mechanism's bounded timeouts.

#### Scenario: stdout_envelope_is_byte_identical

- **WHEN** any command runs, regardless of network state or cache state
- **THEN** stdout contains exactly the same envelope bytes it would print
  with the check disabled

#### Scenario: notification_is_stderr_only

- **WHEN** a newer release exists and the cache TTL has expired
- **THEN** one stderr line names the newer version and stdout is unchanged

#### Scenario: offline_degrades_silently

- **WHEN** the network is unreachable or the cache is corrupt
- **THEN** the check degrades to no notification; the command proceeds
  normally with exit code unchanged

#### Scenario: ci_environments_never_notify

- **WHEN** `CI`, `GITHUB_ACTIONS`, or `TF_BUILD` is non-empty
- **THEN** no check runs and no notification appears

#### Scenario: explicit_opt_out

- **WHEN** `KAYA_UPDATE_CHECK=0` is set
- **THEN** no check runs and no notification appears
