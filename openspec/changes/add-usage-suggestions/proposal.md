# Proposal: add-usage-suggestions

Adopt `genesis::suggestions` so kaya's usage errors carry "did you mean"
hints, matching the rest of the genesis suite.

## Why

`kaya frobnicate` today prints clap's raw "unrecognized subcommand" text
inside the labeled usage envelope — no recovery path, no hint. Every suite
tool that adopted `genesis::suggestions` (dont, wai) attaches a typo-suggestion
footer to exactly this class of error, and kaya already leans on the same
engine indirectly: `genesis::feedback::validate_kind` produces
"unknown kind: 'frotz'. Did you mean …" for the feedback subcommand
(genesis/src/feedback/mod.rs:137-146). The CLI's most common failure — a
misremembered subcommand — is the one place the suite convention is missing.

## What Changes

- Unknown subcommands, unknown flags that name a known subcommand, and
  unknown feedback/kind-adjacent words route through a
  `genesis::suggestions::CommandRegistry` of kaya's command tree;
  close-miss typos gain a "Did you mean `kaya <cmd>`?" hint inside the
  existing usage envelope's `message`.
- The envelope shape does not change: same `ok`, `envelope_kind: "error"`,
  same label (`usage` or the command-scoped labels), same fields. Only the
  message text gains a hint line when a suggestion exists.

## Blast Radius

Message text only. Tests that assert message content exactly (not merely
the label) may need their expected strings extended; the envelope grammar,
labels, and exit codes are untouched.

## Out of Scope

- Suggestion-driven auto-correction or shell aliases.
- Extending hints beyond subcommand/flag/class-word typos (no free-text
  search).
- Interactive prompting.

## Sequencing

This change **creates the `kaya-cli` capability** (new) and owns its
skeleton for this batch: apply it before `add-doctor-dashboard-bridge`,
`add-update-check`, and `dedupe-test-helpers`, whose deltas extend the
same capability. Independent of the fs and git changes.
