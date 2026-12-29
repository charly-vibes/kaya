---
id: kaya.review.layer
kind: intent
statement: "THE kaya.review capability SHALL review the text of one document — extracting prose only (dropping fenced code blocks, inline code span content, and link/image targets), reporting deterministic ARI-based metrics with an overall rank band and per-sentence hard/very-hard tiers behind a 14-word minimum guard, and refusing absent or unreadable documents with labeled failures naming the path — without touching any ledger."
---

# kaya.review — dual-format layer (sidecar)

## Purpose

Standalone text review for the CLI: one document in, one deterministic
`review` envelope out. The formula and thresholds follow the
hemingwayapp.com client engine (journal 2026-12-26): Automated Readability
Index grade clamped at zero, coarse rank bands, per-sentence tiers gated
by the NORMAL profile's minimum-words guard, reading time at 250 words
per minute. Review touches no ledger and emits no events — it is the one
capability that analyzes text instead of compiling research.

## Constraints

| id                  | kind      | expr                                                                                                                                                                                                                                | traces_to     |
|---------------------|-----------|-------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|---------------|
| prose_only_counting | invariant | `metrics count prose only: ```-fenced blocks drop wholesale, backtick-pair spans drop their content, ](url) targets drop the URL and keep the bracketed text`                                                                         | [[kaya.review]] |
| sentence_segmentation | invariant | `sentences split on . ! ? …; a trailing unterminated fragment counts as one sentence; empty fragments count as none`                                                                                                              | [[kaya.review]] |
| ari_formula         | invariant | `grade = max(round(4.71·letters/words + 0.5·words/sentences − 21.43), 0) with letters = alphanumeric characters; an empty or letterless document grades 0 without dividing by zero`                                                  | [[kaya.review]] |
| rank_bands          | invariant | `rank follows the grade bands: clear ≤6, moderate 7–9, hard 10–12, very-hard ≥13`                                                                                                                                                    | [[kaya.review]] |
| sentence_tier_guard | invariant | `a sentence shorter than 14 words is never flagged; otherwise per-sentence grade (sentences=1) ≥14 flags very-hard and ≥10 (below 14) flags hard, in separate non-cumulative tiers`                                                  | [[kaya.review]] |
| reading_time        | invariant | `reading_time_seconds = ceil(words/250·60)`                                                                                                                                                                                          | [[kaya.review]] |
| labeled_failures    | invariant | `an absent document refuses with label missing-document naming the path (exit 1); an unreadable one refuses with label document-io naming the path`                                                                                  | [[kaya.review]] |

## Model

### States
- `reading`
- `analyzed`
- `refused`

### Transitions

| id       | from     | to       | guard                                                                                                            |
|----------|----------|----------|------------------------------------------------------------------------------------------------------------------|
| extract  | reading  | reading  | [[kaya.review.layer.prose_only_counting]] ∧ [[kaya.review.layer.sentence_segmentation]]                            |
| analyze  | reading  | analyzed | [[kaya.review.layer.ari_formula]] ∧ [[kaya.review.layer.rank_bands]] ∧ [[kaya.review.layer.sentence_tier_guard]] ∧ [[kaya.review.layer.reading_time]] |
| reject   | reading  | refused  | [[kaya.review.layer.labeled_failures]]                                                                            |

## Properties

| id                                   | kind | derives_from                              | generator                          | predicate                                        |
|--------------------------------------|------|-------------------------------------------|------------------------------------|--------------------------------------------------|
| clear_document_reports_exact_metrics | unit | [[kaya.review.layer.ari_formula]]         | `plain_thirteen_word_document()`   | `run ⇒ exact letters/words/sentences/reading time, grade 3, rank clear, no flags` |
| negative_raw_score_clamps_to_zero    | unit | [[kaya.review.layer.ari_formula]]         | `short_common_words_document()`    | `run ⇒ grade 0 ∧ rank clear`                      |
| hard_and_very_hard_tiers_counted     | unit | [[kaya.review.layer.sentence_tier_guard]] | `tiered_letter_density_sentences()` | `run ⇒ hard_sentences=1 ∧ very_hard_sentences=1 ∧ rank very-hard` |
| short_letter_heavy_sentence_unflagged | unit | [[kaya.review.layer.sentence_tier_guard]] | `ten_word_fourteen_letter_sentence()` | `run ⇒ both tier counts stay 0`                |
| markdown_scaffolding_ignored         | unit | [[kaya.review.layer.prose_only_counting]] | `document_with_code_and_links()`   | `run ⇒ prose-only letters/words/sentences ∧ grade 0 ∧ rank clear` |
| absent_document_refused_as_missing   | unit | [[kaya.review.layer.labeled_failures]]    | `absent_document_path()`           | `run ⇒ exit 1 ∧ label missing-document naming the path` |

## Requirements
### Requirement: Layer sidecar contract

This sidecar is the dual-format layer for the `kaya.review` capability and
SHALL be deployed verbatim by the archive companion; the plain delta in
`spec.md` beside it is its openspec face.

#### Scenario: Archive deploys the layer

- **WHEN** the change `add-review-command` is archived after its
  scenarios have executing contract tests
- **THEN** the capability deploys with this layer attached fail-closed
