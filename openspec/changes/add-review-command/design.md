# Design

## Context

kaya's CLI surface is a clap `Command` enum in `src/main.rs` dispatching to
`pub(crate)` entry functions in `src/commands/*.rs`, each returning
`Result<Envelope, Failure>`; the dispatch tail maps a `Failure` onto the
error envelope and `emit` handles exit codes. Every capability spec ships
dual-format: a plain openspec delta (`spec.md`) and an espectacular layer
sidecar (`layer.md`) whose scenarios bind to contract tests via
`.espectacular/<capability>/<scenario>.toml` runners. The analysis rules
themselves are already decided by prior art: the hemingwayapp.com client
engine, reverse engineered and journaled (2026-12-26), including its exact
ARI formula, the NORMAL profile's 14-word minimum-sentence guard, and the
hard/very-hard tier thresholds. A red test suite (`tests/review.rs`, four
tests) already exists in the worktree as the contract-test shape; it
predates this change's artifacts and the apply phase reconciles it against
the approved spec.

## Goals / Non-Goals

**Goals:**

- One standalone command, zero ledger coupling: `kaya review <document>`
  must run in any directory, with or without `.kaya/`.
- Deterministic, hand-verifiable output: every envelope number follows
  from the document text by the journaled formula.
- The house discipline: labeled failures, one JSON envelope, contract
  tests bound to scenarios in `.espectacular`.

**Non-Goals:**

- The nine lexical checks (adverbs, passive voice, qualifiers,
  intensifiers, weak-verb use, fillers, hidden actions, negative/indirect,
  complex words) — a future delta if wanted.
- ACCESSIBLE/TECHNICAL threshold profiles; only NORMAL ships now.
- Fix/suggestion generation of any kind.
- Ledger events: review records nothing into `.kaya/ledger.jsonl`.

## Decisions

- **Standalone command, no ledger**: review is an analysis primitive, not
  a capture. It emits no events, so no event schema, adapter, or
  projection changes — the blast radius stays at one module plus the two
  dispatch lines. Alternative (recording a review event) rejected: it
  would couple a pure function to the ledger's digest semantics and force
  a `kaya init` precondition on every review.
- **Analysis lives in `src/commands/review.rs`, not `src/`**: the helpers
  (`strip_markdown`, `split_sentences`, `ari`, `rank`,
  `flagged_sentences`) are command glue, not ledger-grade library code;
  if a second caller ever needs them (e.g. reviewing during build), they
  graduate to `src/` then — not before.
- **Letters are `char::is_alphanumeric()`**, not ASCII `\w`: the corpus is
  Spanish-first, so `á é í ó ú ñ` must count as letters; ASCII word
  classes would misgrade accented prose. Digits count as letters, matching
  the `\w` behavior the mapped engine observed.
- **Per-sentence tiers are non-cumulative**: a very-hard sentence is not
  also counted as hard, mirroring the observed engine's separate
  highlight classes. The guard applies before grading: a 13-word sentence
  is never flagged even at absurd letter density.
- **Markdown stripping is scanner-based, not regex**: line-level fence
  toggling, backtick-pair segment dropping, and a `](...)` target
  scanner — no new dependency, deterministic on the constructs the spec
  names. Unclosed constructs (odd backtick count, unclosed fence) drop
  their tail; the spec's prose extraction requirement doesn't promise
  more.
- **`reading_time_seconds` is an integer, ceil'd**: `words/250·60` at
  u64 precision avoids float leakage into the envelope; zero words
  reports zero seconds.

## Risks / Trade-offs

- **Rank bands are our choice, not the observed product's**: the mapped
  engine exposes raw grades; the clear/moderate/hard/very-hard bands are
  kaya's presentation layer. If they feel wrong in use, they re-band
  behind the same grade — an envelope field change, not a formula change.
- **Markdown coverage is deliberately narrow** (fences, inline spans,
  link targets): headings, emphasis markers, and tables still count their
  markers as words where alphanumeric (`#` does not; `**bold**` counts
  `bold` fine). Widening coverage is additive inside
  `strip_markdown`.
- **UTF-8 only**: a non-UTF-8 document refuses with `document-io` rather
  than lossy-decoding. Binary review is out of scope.

## Open Questions

- None blocking. The red tests in the worktree already encode the four
  scenario shapes; the apply phase reconciles any drift against the
  approved spec before going green.
