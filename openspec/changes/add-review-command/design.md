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
  complex words) — a future delta if wanted. The style-book review
  (Strunk, Gordon) filed the punctuation-hygiene and misuse-lookup subset
  as the follow-up change `add-style-checks`; the nine-check battery
  stays its own.
- ACCESSIBLE/TECHNICAL threshold profiles; only NORMAL ships now.
- Fix/suggestion generation of any kind.
- Ledger events: review records nothing into `.kaya/ledger.jsonl`.

## Decisions

- **The core is its own crate, `kaya-review`, a workspace member**: zero
  dependencies, pure functions, `review(&str, Language) -> ReviewReport`.
  Alternative (a `pub mod review` inside the `kaya` lib) rejected: the
  lib pulls chrono/genesis-vibes/ulid/sha2, so a wasm consumer would
  drag a research compiler into the browser for a string function, and
  the text-analysis primitive would be versioned on the compiler's
  release cadence. Independence is the requirement; a zero-dep crate is
  the cheapest honest form of it — `cargo check -p kaya-review --target
  wasm32-unknown-unknown` is the wasm gate, wired into CI via a
  `wasm-check` just recipe.
- **The metric stays language-agnostic**: `is_alphanumeric` already
  counts `á é ñ`, and `. ! ? …` segment both languages — Spanish's
  inverted `¡¿` are openers, not terminators, so they need no
  segmentation rule. A language profile therefore carries stopword sets
  (for detection) and future lexical-check hooks, never a different
  formula. English and Spanish ship; French et al. are one variant +
  one profile entry + tests away.
- **Detection is stopword scoring with a documented default**: on the
  stripped prose, tokens are trimmed of non-alphanumeric edges and
  Unicode-lowercased, matched exactly against each profile's stopword
  set; the higher hit count wins; equal scores — including zero hits in
  both sets — resolve to English. Deterministic, allocation-cheap, no
  dependency on scripting heuristics or unicode ranges that misclassify
  accented English. Explicit `--language en|es` always overrides.
  Alternative (no detection, explicit only) rejected: "works in English
  and Spanish" should not demand configuration for the common case.
- **The stopword sets are enumerated in the spec, disjoint, ~20 words**:
  detection outcomes are contract-visible, so the sets cannot live only
  in code — a stateless implementer must reproduce the same resolution.
  Disjointness keeps every hit a signal (a word in two sets would count
  for both and shift ties); Spanish `a` and English `a` are the
  collisions that rule removes. Growing a set is then a spec delta, not
  a silent data change.
- **`words` are whitespace-delimited tokens with attached punctuation**:
  `mundo.` is one word, `state-of-the-art` is one word. This matches the
  mapped engine's observed counting and the drafted red tests; trimming
  punctuation per token would change every metric for zero benefit.
- **`round` is half-away-from-zero** (Rust's `f64::round`, what the
  journal's `round()` mapped to): the tie rule is contract-visible at
  e.g. raw 10.5 — half-even would grade 10 where away-from-zero grades
  11 — so the spec names it rather than assuming C's `lrint`.
- **Consecutive terminators collapse** (`.`, `...`, `!?` all act as one
  break): the empty-fragment rule from the mapped engine's segmenter.
  Decimals (`3.14`) and abbreviations (`Dr.`) still split — a recorded
  limitation, honest about the MVP rather than smuggling in an
  abbreviation dictionary.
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
  u64 precision avoids float leakage into the report; zero words reports
  zero seconds.
- **The envelope mapping stays CLI-side**: `kaya-review` returns a plain
  `ReviewReport` struct; the kaya CLI maps it onto its envelope JSON.
  A future wasm consumer maps it onto whatever its host wants — serde
  is deliberately absent from the crate until a serialization need is
  real (adding `serde` behind a feature is additive).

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
- **Stopword sets are small, hand-curated, and spec-pinned** (~20 words
  per shipped language, disjoint): detection only needs a
  dominant-language signal, not linguistic completeness. Growing a set
  is a data change inside the profile — and a spec delta, because the
  sets are contract.
- **The report gains a `language` field**: an additive envelope change;
  nothing else in the output shape moves.
- **Amnesia-test hardening (spec review 2026-12-29)**: the spec now pins
  the words definition, the round tie rule, the detection procedure and
  its exact stopword sets, named fixtures for the exact-metrics
  scenarios, ReviewReport's field list, profile codes, and the
  document-io exit code — a stateless implementer no longer guesses
  anything the envelope exposes.

## Open Questions

- None blocking. The red tests in the worktree already encode four of
  the scenario shapes; the apply phase reconciles them against the
  approved spec — including moving the single-language analysis helpers
  into the `kaya-review` crate — before going green.
