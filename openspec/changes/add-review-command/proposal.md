# Proposal: add-review-command

## Why

kaya compiles a research record from artifacts a project already produces,
but offers no way to assess the prose of a document itself — the artifacts
it reads and the posts, posts' drafts, and README files researchers write
around them. The hemingwayapp.com reverse engineering (journal
2026-12-26; omp session `01a2a265`) mapped that product's review engine and
confirmed it is fully client-side and deterministic: an Automated
Readability Index grade, per-sentence hard/very-hard tiers behind a
minimum-words guard, and prose counting that ignores markdown scaffolding.
That is exactly a review primitive kaya can own as a first-class command —
no network, no ledger, one JSON envelope (ticket kaya-ac3).

## What Changes

- Name: a new independent crate `kaya-review`, a workspace member with
  **zero dependencies**, hosting the analysis core as pure functions
  `review(&str, Language) -> ReviewReport` and the language machinery —
  compilable to `wasm32-unknown-unknown` with `cargo check -p
  kaya-review --target wasm32-unknown-unknown`, with no filesystem,
  network, or ledger coupling. This is the whole point: the reviewer is
  a text-analysis primitive any toolshed tool (or a browser, via wasm)
  can call; kaya's CLI is just its first consumer.
- Name: `kaya review <document>`, a thin CLI wrapper over that core — it
  touches no ledger and requires no `.kaya/` directory. It reads a
  markdown/text document, hands the text to `kaya_review`, and reports
  the deterministic readability metrics in the standard envelope
  (`envelope_kind: "review"`): `letters` (alphanumeric characters),
  `words`, `sentences` (`. ! ? …` terminators; a trailing unterminated
  fragment counts as one sentence), `reading_time_seconds` =
  ceil(words/250·60), `grade` = max(round(4.71·L/W + 0.5·W/S − 21.43),
  0), `rank` banded clear ≤6 / moderate 7–9 / hard 10–12 / very-hard ≥13,
  per-sentence flag counts `hard_sentences` / `very_hard_sentences`, and
  the resolved `language`.
- Languages: English and Spanish ship as the first two profiles; the CLI
  takes `--language auto|en|es` (default `auto`). Detection scores
  profile stopword sets over the document's lowercased words and picks
  the higher scorer — ties and signal-less documents default to English,
  a documented rule, and explicit selection always overrides detection.
  The formula itself is script-agnostic (alphanumeric letters already
  count `á é ñ`), so a profile carries the language's stopword set and
  future lexical-check hooks, not a different metric.
- Extensibility contract: adding a language is one `Language` variant
  plus one profile entry (stopwords, display code) and its tests — no
  changes to the metric, the segmenter, or the CLI plumbing. The core
  API refuses an unknown code with the labeled failure
  `unsupported-language`, naming the code; on the CLI, clap's value enum
  surfaces the same refusal class as its usual usage error.
- Per-sentence tiers follow the mapped NORMAL profile: a sentence shorter
  than 14 words is never flagged regardless of letter density; otherwise
  its per-sentence grade (sentences=1) flags hard at ≥10 and very-hard at
  ≥14, counted in separate non-cumulative tiers.
- Failure discipline: an absent document refuses with the labeled failure
  `missing-document` (exit 1, `envelope_kind: "error"`), naming the path —
  the same labeled-error class shape as `missing-ledger`. Unreadable
  (non-UTF-8 or I/O-failing) documents refuse with `document-io`.
- `src/main.rs`: a `Review { document, language }` clap variant and its
  dispatch arm; `src/commands/review.rs` shrinks to the wrapper (file
  read, envelope mapping); all analysis moves into the `kaya-review`
  crate (`strip_markdown`, `split_sentences`, `ari`, `rank`,
  `flagged_sentences`, language profiles, detection).
- Not in scope, recorded as future deltas: Hemingway's nine lexical checks
  (adverbs, passive voice, qualifiers, intensifiers, weak-verb use,
  fillers, hidden actions, negative/indirect, complex words), the
  ACCESSIBLE/TECHNICAL threshold profiles, any ledger interaction (review
  emits no events), fix/suggestion generation, and the JS/wasm-bindgen
  glue package — "compiles to wasm" is the gate here, an npm-facing
  binding is its own change.
- Spec deltas: new capability `kaya-review` (ADDED requirements), with its
  dual-format layer sidecar and `.espectacular` bindings for the new
  scenarios, in the change overlay and under the deployed capability path.

## Impact

- Specs: `kaya-review` ADDED (one capability, ten requirements and
  eighteen scenarios). No existing capability is MODIFIED — review reads
  no ledger, projects nothing, and renders nothing.
- Code: new workspace crate `kaya-review/` (lib only, zero dependencies);
  `Cargo.toml` gains the workspace table and the path dependency;
  `src/commands/review.rs` (new wrapper), `src/commands/mod.rs` (one
  module line), `src/main.rs` (one variant + one dispatch arm), contract
  tests in `tests/review.rs` (CLI envelope shapes) plus the crate's own
  unit tests (analysis + languages + detection), a `wasm-check` just
  recipe wired into `just ci`, README command list + one-line entry.
- Tickets: kaya-ac3.
