# Design

## Context

The shipped `kaya-review` crate (kaya-23t language machinery, kaya-ju5
analysis core, kaya-h9g thin CLI, kaya-c09 wasm gate, kaya-5q5 bindings)
reports nine document-level fields. Its spec recorded fix/suggestion
generation as a non-goal and the nine hemingwayapp checks as a future
delta. The author has now directed (2026-12-29): sentence-level unit,
full advisory battery, hierarchy always in the default envelope.

## Goals / Non-Goals

**Goals:**

- Paragraph → sentence hierarchy with pure rollups and level-local grades.
- Deterministic drivers: the formula's own inputs, per sentence.
- The nine-check battery with spec-pinned detection rules and word lists.
- Mechanical fixes only: measured split effects and named word candidates.
- Divergence note between document band and hardest paragraph band.

**Non-Goals:**

- Synonym dictionaries, rewrites, or any generated prose.
- Style-book checks (punctuation hygiene, misuse lookup) — those stay in
  the separate `add-style-checks` change.
- A flag or opt-in: the hierarchy is always on (author decision).
- Clauses/sub-sentence units — the sentence is the formula's atom.

## Decisions

- **Divergence is one-directional.** The note fires only when the
  document grades 9 or lower while a paragraph grades 10 or higher. The
  drafted reverse direction (document 10+, every paragraph 9-) is
  arithmetically unreachable — the document raw score is a weighted
  average of paragraph raw scores, so it cannot round past the band
  boundary below its hardest paragraph; the RO5U cycle caught it when no
  firing fixture could be constructed, and the dead branch was removed.
- **Grades are level-local; counts are rollups.** ARI ratios are not
  decomposable: document grade keeps the shipped whole-prose formula,
  paragraph grade runs the same formula over the paragraph, sentence grade
  runs it at sentences=1. Letters/words/sentences/tier counts are exact
  sums of children whenever every fragment terminates within its
  paragraph; an unterminated paragraph (a fragment spanning blocks) keeps
  the document's shipped whole-prose count — the shipped nine-field
  semantics are the pass-to-pass contract and win (found by the shipped
  headings fixture: 3 no-terminator blocks count one whole-prose
  fragment). A document can grade clear while containing a very-hard
  paragraph; the divergence note names it instead of hiding it.
- **Paragraph boundaries are blank lines, nothing smarter.** After
  stripping, a line that is empty after trimming ends a paragraph;
  consecutive blanks collapse; a fenced block collapses to one empty line
  and therefore ends a paragraph (shipped strip behavior already produces
  this). Heading-adjacent text without a blank line stays one paragraph —
  the shipped no-special-casing rule, unchanged.
- **Drivers are the formula's terms, not prose.** raw = c1 + c2 − 21.43
  with c1 = 4.71·(L/W), c2 = 0.5·(W/S). The driver is `letters-per-word`
  when c1 ≥ c2, else `words-per-sentence`; both numbers are reported with
  the raw pre-clamp score and whether the clamp fired. This is why-labels
  with no judgment: the reader sees which term dominates.
- **Split suggestions are exhaustive-search, not heuristics.** For a
  sentence grading ≥10 at sentences=1: candidate gaps are (a) after a
  `,` `;` `:` `—` token, (b) immediately before a conjunction from the
  pinned list {and, but, or, so, yet, for, nor}; if no such gap exists,
  every inter-word gap. Choose the gap minimizing max(left grade,
  right grade) (ties → smallest gap). Suggest only when the resulting max
  is strictly below the original grade; report the measured from/to
  bands. Deterministic, hand-verifiable, and honest about scope: it moves
  the metric, nothing else.
- **Check rules are suffix/list rules with pinned vocabularies**, in the
  same spirit as the stopword sets: detection outcomes are
  contract-visible, so the lists live in the spec, not only in code.
  Word-token definition is the shipped one (whitespace tokens, edges
  trimmed, Unicode-lowercased). Lists are disjoint where overlap would
  double-flag (qualifiers vs intensifiers).
- **Findings are one flat list with coordinates** (check kind, paragraph
  index, sentence index, word index, word), mirrored by per-sentence
  index references — machine-tractable without nested duplication.
- **Envelope grows in place.** The nine shipped fields keep names, types,
  and semantics; `paragraphs`, `findings`, `suggestions`, `divergence`
  join the data object. The key-set contract scenario is re-pinned to the
  new field set. `envelope_kind` stays `review`.

## Risks / Trade-offs

- Breaking envelope change (author-directed): consumers of the nine-field
  shape must migrate; the changelog records it under Unreleased with the
  new key set.
- Suffix heuristics misfire ("early" is not an adverb; "nation" is not a
  hidden action) — the exception list and length floors are pinned in the
  spec, so misfires are contract, not bugs; widening them is a spec delta.
- Passive detection is adjacency-windowed (be-verb + ≤2 tokens + "ed"/irregular
  participle) — false positives are possible ("the heated debate" via
  "was heated debate"? no: window requires the participle within two
  tokens of the be-verb; "was a heated" escapes at distance 2 only when
  the intervening token is not the participle). The window is the pinned
  contract.
- Syllable counting is a vowel-group heuristic with a silent-e rule —
  imperfect on loan words; pinned and honest.

## Open Questions

- None blocking. Envelope-compat and fix-aggressiveness were decided by
  the author (2026-12-29): always-on, full battery.
