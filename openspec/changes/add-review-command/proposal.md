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

- Name: `kaya review <document>`, a standalone CLI command — it touches no
  ledger and requires no `.kaya/` directory. It reads a markdown/text
  document, strips the scaffolding prose metrics must ignore (fenced code
  blocks wholesale, inline code spans' content, `](url)` link/image
  targets while bracketed text survives), and reports deterministic
  readability metrics in the standard envelope (`envelope_kind: "review"`):
  `letters` (alphanumeric characters), `words`, `sentences`
  (`. ! ? …` terminators; a trailing unterminated fragment counts as one
  sentence), `reading_time_seconds` = ceil(words/250·60),
  `grade` = max(round(4.71·L/W + 0.5·W/S − 21.43), 0), `rank` banded
  clear ≤6 / moderate 7–9 / hard 10–12 / very-hard ≥13, and per-sentence
  flag counts `hard_sentences` / `very_hard_sentences`.
- Per-sentence tiers follow the mapped NORMAL profile: a sentence shorter
  than 14 words is never flagged regardless of letter density; otherwise
  its per-sentence grade (sentences=1) flags hard at ≥10 and very-hard at
  ≥14, counted in separate non-cumulative tiers.
- Failure discipline: an absent document refuses with the labeled failure
  `missing-document` (exit 1, `envelope_kind: "error"`), naming the path —
  the same labeled-error class shape as `missing-ledger`. Unreadable
  (non-UTF-8 or I/O-failing) documents refuse with `document-io`.
- `src/main.rs`: a `Review { document: PathBuf }` clap variant and its
  dispatch arm; `src/commands/review.rs` holds the command body and the
  analysis helpers (`strip_markdown`, `split_sentences`, `ari`, `rank`,
  `flagged_sentences`).
- Not in scope, recorded as future deltas: Hemingway's nine lexical checks
  (adverbs, passive voice, qualifiers, intensifiers, weak-verb use,
  fillers, hidden actions, negative/indirect, complex words), the
  ACCESSIBLE/TECHNICAL threshold profiles, any ledger interaction (review
  emits no events), and fix/suggestion generation.
- Spec deltas: new capability `kaya-review` (ADDED requirements), with its
  dual-format layer sidecar and `.espectacular` bindings for the new
  scenarios, in the change overlay and under the deployed capability path.

## Impact

- Specs: `kaya-review` ADDED (one capability, four requirements). No
  existing capability is MODIFIED — review reads no ledger, projects
  nothing, and renders nothing.
- Code: `src/commands/review.rs` (new), `src/commands/mod.rs` (one module
  line), `src/main.rs` (one variant + one dispatch arm), contract tests in
  `tests/review.rs` (four, documented in tasks.md), README command list +
  one-line entry.
- Tickets: kaya-ac3.
