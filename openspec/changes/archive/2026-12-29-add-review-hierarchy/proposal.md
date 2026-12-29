# Proposal: add-review-hierarchy

## Why

`kaya review` ships a flat report: nine document-level numbers and two tier
counts. It cannot say *which* paragraph drags the document, *which* sentence
is hard, *why* it grades that way (the formula's actual inputs), or what
mechanical change would move the number. Researchers assessing prose around
their record need the hierarchy (document → paragraph → sentence), the
drivers, and the fix. The shipped spec recorded this as an explicit
non-goal; this change supersedes that non-goal decision with the author's
direction (2026-12-29): sentence unit, full advisory battery, hierarchy
always on in the default envelope.

## What Changes

- Name: the `ReviewReport` grows from nine scalar fields to the nine
  shipped fields (unchanged meanings) plus `paragraphs`, `findings`,
  `suggestions`, and `divergence` — the hierarchy and its diagnostics are
  always on, no flag.
- Name: paragraphs are blank-line-delimited blocks of the stripped prose;
  each carries the same metrics as the document plus its sentence details;
  document letters/words/sentences and tier counts are exact sums of their
  children (pure rollup — only grades are level-local).
- Name: every sentence carries its formula drivers (`letters_per_word`
  vs `words_per_sentence` contribution, per the 4.71/0.5 coefficients),
  its raw pre-clamp score, and its check findings.
- Name: the nine-check advisory battery ships: adverbs, passive voice,
  qualifiers, intensifiers, weak verbs, fillers, hidden actions
  (nominalizations), negative/indirect phrasing, complex words — each with
  a spec-pinned, deterministic detection rule (suffix rules, disjoint
  word lists, be-verb + participle windows). No network, no dictionary
  downloads, zero dependencies.
- Name: mechanical fix suggestions: for each hard/very-hard sentence, a
  best split point (punctuation/conjunction-preferring, minimal resulting
  max grade, measured from/to effect); for letters-per-word drivers, the
  longest words named as candidates; for paragraph-level drag, a pointer
  to its worst sentence. No rewrites, no synonyms, no prose advice.
- Name: divergence note: when the document's grade stays at 9 or lower
  while a paragraph grades 10 or higher, the report says so with both
  numbers — "the document averages out its worst paragraph" is a
  reportable fact. (The drafted reverse direction is arithmetically
  unreachable — the document raw score never rounds below its hardest
  paragraph — and was dropped at RO5U.)

## Impact

- Affected specs: `kaya-review` (MODIFIED report shape; ADDED hierarchy,
  drivers, fixes, checks requirements)
- Stacked on `add-review-command`: the MODIFIED requirement targets the
  `kaya-review` spec that change deploys. Until that change is archived
  (post-merge), strict validation reports an archive-refusal for the
  MODIFIED requirement — expected sequencing, not a defect. All ADDED
  requirements validate standalone.
- The nine shipped fields keep their exact meanings and values — every
  shipped scenario metric is unchanged. The envelope data key set grows
  (breaking the nine-field key-set contract by direction of the author);
  the shipped scenario runners keep passing, the key-set runner is
  re-pinned to the new shape.
- Affected code: `crates/kaya-review` (hierarchy + checks modules),
  `src/commands/review.rs` (envelope mapping only), `tests/`.
