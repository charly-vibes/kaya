# Tasks: add-review-hierarchy

Tickets: one per task group, filed in bd under this change. Red → green
per group; the shipped suite is pass-to-pass regression for tasks 1–4 and
the envelope key-set scenario re-pins in task 5.

## 1. Red — hierarchy core and its failing tests

- [ ] 1.1 `ParagraphReport`/`SentenceReport`/`FlagStatus`/`Drivers`
      types + `review` hierarchy fields in `crates/kaya-review`
      (skeleton, `todo!()` bodies): paragraph splitting on blank lines
      of the stripped prose, rollups, level-local grades.
- [ ] 1.2 Crate tests (red first): counts-roll-up-exactly,
      paragraph-grades-are-level-local (30-word vs 3-word paragraphs),
      collapsed-fence-ends-paragraph, shipped-metrics-unchanged
      (the 13-word document at the crate level).

## 2. Red — drivers, checks, suggestions, divergence

- [ ] 2.1 Sentence drivers (raw, clamped, dominant) + tests:
      drivers-report-the-formula's-own-inputs, negative-clamp-reported.
- [ ] 2.2 The nine checks with spec-pinned lists + tests:
      suffix/list checks fire, exception/boundary words silent,
      disjoint-lists-never-double-flag.
- [ ] 2.3 Split suggestions (gap ordering, minimal-max choice, tie rule,
      no-improvement omission) + tests: punctuation-gap-wins,
      no-improving-candidate-emits-nothing, all-gaps-candidate.
- [ ] 2.4 Word-candidate suggestions + test: longest-words-named.
- [ ] 2.5 Divergence note + tests: clear-document-averages-out,
      concordance-carries-no-note; coordinates ordering test.

## 3. Green — implementations

- [ ] 3.1 Hierarchy core green (task 1 bodies).
- [ ] 3.2 Drivers + checks green (2.1, 2.2).
- [ ] 3.3 Suggestions + divergence green (2.3–2.5).

## 4. Envelope v2 and CLI

- [ ] 4.1 `envelope_data` maps the extended report; envelope key-set
      scenario re-pinned to the new field set; `cargo test` full suite
      green, regression-clean.
- [ ] 4.2 `tests/review.rs` gains the hierarchy/driver/finding/suggestion
      integration pins (envelope-mirrors-extended-fields, shipped-values
      unchanged, a divergence case, a split-suggestion case).

## 5. Bindings, docs, ship

- [ ] 5.1 Espectacular runners for every new scenario under
      `.espectacular/changes/add-review-hierarchy/kaya-review/`;
      `ah check --changes add-review-hierarchy` green with `--run-tests`.
- [ ] 5.2 README (hierarchy + battery in the review row), CHANGELOG
      Unreleased; `just lint && just test`; `just ci`.
- [ ] 5.3 PR + post-merge `openspec archive add-review-hierarchy`
      (HITL/push-gated per fleet policy).
