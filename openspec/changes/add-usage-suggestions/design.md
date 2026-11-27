# Design: add-usage-suggestions

## Context

kaya's dispatch (src/main.rs:336-360) maps clap parse failures to labeled
envelopes. Generic usage errors carry clap's message verbatim. The suite
standard for recovery hints is `genesis::suggestions::SuggestionEngine` +
`CommandRegistry` (port from wai); kaya already consumes it transitively
through `genesis::feedback`'s kind validation.

## Goals / Non-Goals

- Goal: hints on the generic usage surface only, at one interception point.
- Non-goal: touching command-scoped usage contracts (`check` exits 2,
  `kaya.verification.*`; `impact`; `acknowledge`) — their specs pin exact
  exit codes and label namespaces.
- Non-goal: auto-correction, aliases, or interactive flows.

## Decisions

**Intercept in the `_ =>` usage arm, not in clap.** Discovered during
orientation: clap 4.6 already emits its own close-match tip for subcommand
typos ("tip: a similar subcommand exists: 'status'") inside the raw
message, so today's behavior is a hint in clap's private format. The
change extracts the offending token from the clap error
(`ContextKind::InvalidSubcommand`) and, when the genesis engine finds a
close match, replaces clap's tip with the suite-standard sentence
("Unknown command 'statu'. Did you mean 'status'?") — same position, same
envelope, cross-tool wording. When the engine finds nothing, clap's raw
text passes through untouched. The registry is built from kaya's
subcommand names; one allocation per failed invocation — error paths
only, never the happy path.

**Threshold = suite default.** No kaya-local tuning; the point is
cross-tool comparability of behavior.

**Why enrich the message, not a new field?** The envelope's field set is a
fleet-facing contract pinned by tests (tests/cli.rs:31-33 etc.); the hint is
human-recovery text, which is what `message` is for.

## Risks / Trade-offs

- The suite-default threshold (0.6 similarity) judges some
  human-distant words close: the engine maps `frobnicate` → `promote`.
  kaya relays the engine's verdict rather than tuning a local threshold —
  cross-tool comparability is the point; `xylophone`-class words stay
  bare.
- Tests asserting exact usage messages may need their expected text
  extended — only where a suggestion genuinely fires.
- A near-miss that is genuinely meant (e.g. an abbreviated word) shows a
  hint that "did you mean" — acceptable; the envelope still refuses.

## Migration Plan

1. Red: test `kaya statu` → hint present; `kaya frobnicate` → unchanged.
2. Green: registry + engine in the usage arm; `genesis::suggestions`
   already reachable via the existing dependency.
3. Verify: full `cargo test`, `ah check --run-tests`, strict validate.
