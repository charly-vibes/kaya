## ADDED Requirements

### Requirement: Wire-shape assertions are single-sourced

The success-envelope shape assertions (warnings `[]`, hints `[]`, meta
`{}`, no `error` key on success, `envelope_version "0.1"`) SHALL exist in
exactly one shared test helper consumed by every integration suite that
asserts the shape, so a wire-contract change is verifiable by one diff.
Suite behavior SHALL NOT change: every test binary runs the same scenarios
with the same assertions as before the extraction.

#### Scenario: helpers_are_shared_not_duplicated

- **WHEN** the integration suites are searched for local definitions of
  `parse_envelope`, `assert_success_envelope`, or the `kaya` command builder
- **THEN** only the shared module defines them; suites import it

#### Scenario: suites_pass_unchanged

- **WHEN** `cargo test` runs after the extraction
- **THEN** every test binary passes with no scenario modified
