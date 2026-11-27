## ADDED Requirements

### Requirement: Generic usage errors hint at the closest command

For the CLI's generic usage surface (an unknown subcommand or unknown
top-level argument before dispatch), when the offending text is close to a
real subcommand name, the usage error envelope SHALL name the closest known
alternative ("Did you mean `kaya <cmd>`?") inside its `message`, using the
suite-standard suggestion engine (`genesis::suggestions`) over kaya's
command tree. When no alternative is close, the message SHALL remain the
unlabeled clap text.

#### Scenario: typoed_subcommand_names_the_closest_command

- **WHEN** `kaya statu` runs in any directory
- **THEN** the envelope is a `usage` error whose message carries the
  suite-standard sentence "Unknown command 'statu'. Did you mean
  'status'?" and drops clap's own tip line

#### Scenario: distant_unknown_word_stays_bare

- **WHEN** `kaya xylophone` runs in any directory
- **THEN** the envelope is a `usage` error whose message is unchanged from
  the pre-change clap text (no hint inserted)

#### Scenario: hint_never_alters_label_or_exit_code

- **WHEN** a typoed top-level invocation gains a hint
- **THEN** the envelope keeps `envelope_kind: "error"`, the `usage` label,
  and exit code 1

### Requirement: Suggestions change message text only

Adopting suggestions SHALL NOT alter the envelope field set, labels, exit
codes, or dispatch order on any usage surface. Command-scoped usage
contracts (`check`, `impact`, `acknowledge`) SHALL remain governed by their
own capabilities (`kaya.verification.*`, `kaya.impact.*`,
`kaya.acknowledge.*`), including value-level typos inside those surfaces
(a valid flag with a misspelled value is not hinted by this change).

#### Scenario: envelope_field_set_unchanged

- **WHEN** any typoed top-level invocation produces a hint
- **THEN** the envelope carries the same fields and label as the pre-change
  refusal (message text only differs)

#### Scenario: command_scoped_usage_contracts_untouched

- **WHEN** `kaya check` is invoked with an invalid flag value
- **THEN** it exits 2 with a `kaya.verification.*` error envelope exactly as
  the kaya-verification capability already requires
