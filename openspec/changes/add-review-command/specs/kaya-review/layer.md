---
id: kaya.review.layer
kind: intent
statement: "THE kaya.review capability SHALL review the text of one document through a zero-dependency, wasm-portable core — pure functions over text extracting prose only (dropping fenced code blocks, inline code span content, and link/image targets), reporting deterministic ARI-based metrics with an overall rank band and per-sentence hard/very-hard tiers behind a 14-word minimum guard — resolving each review to a shipped language profile (English, Spanish) via explicit selection or deterministic stopword detection, refusing absent or unreadable documents and unknown language codes with labeled failures naming the offender, without touching any ledger."
---

# kaya.review — dual-format layer (sidecar)

## Purpose

Standalone text review: one document in, one deterministic report out —
as a pure, zero-dependency crate (`kaya-review`) any tool can call,
compilable to `wasm32-unknown-unknown` so a browser can run the same
analysis; kaya's CLI is its first consumer, a thin wrapper. The formula
and thresholds follow the hemingwayapp.com client engine (journal
2026-12-26): Automated Readability Index grade clamped at zero, coarse
rank bands, per-sentence tiers gated by the NORMAL profile's
minimum-words guard, reading time at 250 words per minute. English and
Spanish ship as the first two profiles; the metric is language-agnostic,
so profiles carry stopword detection and future lexical-check hooks,
never a different formula. Review touches no ledger and emits no events.

## Constraints

| id                  | kind      | expr                                                                                                                                                                                                                                | traces_to     |
|---------------------|-----------|-------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|---------------|
| independent_core    | invariant | `the analysis lives in the kaya-review crate as pure functions review(&str, Language) -> ReviewReport — zero dependencies, no filesystem/network/ledger/clock access — compiles for wasm32-unknown-unknown, and ReviewReport carries exactly letters, words, sentences, reading_time_seconds, grade, rank, hard_sentences, very_hard_sentences, language; the CLI is a thin wrapper (file read, core call, envelope mapping)` | [[kaya.review]] |
| prose_only_counting | invariant | `metrics count prose only: ```-fenced blocks drop wholesale, backtick-pair spans drop their content, ](url) targets drop the URL and keep the bracketed text`                                                                         | [[kaya.review]] |
| sentence_segmentation | invariant | `sentences split on . ! ? …; consecutive terminators act as one break (empty fragments discarded, ... included); a trailing unterminated fragment counts as one sentence; decimals (3.14) and abbreviations (Dr.) split — no special-casing in this delta` | [[kaya.review]] |
| ari_formula         | invariant | `grade = max(round-half-away-from-zero(4.71·letters/words + 0.5·words/sentences − 21.43), 0) in f64; letters = alphanumeric characters (accents included); words = whitespace-delimited tokens with attached punctuation; an empty or letterless document grades 0 without dividing by zero` | [[kaya.review]] |
| rank_bands          | invariant | `rank follows the grade bands: clear ≤6, moderate 7–9, hard 10–12, very-hard ≥13`                                                                                                                                                    | [[kaya.review]] |
| sentence_tier_guard | invariant | `a sentence shorter than 14 words is never flagged; otherwise per-sentence grade (sentences=1) ≥14 flags very-hard and ≥10 (below 14) flags hard, in separate non-cumulative tiers`                                                  | [[kaya.review]] |
| reading_time        | invariant | `reading_time_seconds = ceil(words/250·60)`                                                                                                                                                                                          | [[kaya.review]] |
| language_profiles   | invariant | `English (en) and Spanish (es) ship as the first two profiles with disjoint stopword sets enumerated in the capability spec; the report resolves language from explicit selection or detection; the metric is language-agnostic — a profile carries stopword detection and future check hooks, never a different formula; adding a language is one variant plus one profile entry (code, disjoint set) and its tests` | [[kaya.review]] |
| deterministic_detection | invariant | `auto runs on the stripped prose: tokens are whitespace-delimited words trimmed of non-alphanumeric edges and Unicode-lowercased, matched by exact equality against each stopword set; the higher hit count wins; equal scores — including zero hits in both sets — resolve to en; explicit selection always overrides detection` | [[kaya.review]] |
| labeled_failures    | invariant | `every labeled failure exits 1 with an error envelope: an absent document refuses with label missing-document naming the path; an unreadable one refuses with label document-io naming the path; an unknown language code refuses with label unsupported-language naming the code` | [[kaya.review]] |

## Model

### States
- `reading`
- `analyzed`
- `refused`

### Transitions

| id       | from     | to       | guard                                                                                                            |
|----------|----------|----------|------------------------------------------------------------------------------------------------------------------|
| extract  | reading  | reading  | [[kaya.review.layer.prose_only_counting]] ∧ [[kaya.review.layer.sentence_segmentation]]                            |
| analyze  | reading  | analyzed | [[kaya.review.layer.ari_formula]] ∧ [[kaya.review.layer.rank_bands]] ∧ [[kaya.review.layer.sentence_tier_guard]] ∧ [[kaya.review.layer.reading_time]] ∧ [[kaya.review.layer.language_profiles]] ∧ [[kaya.review.layer.deterministic_detection]] |
| reject   | reading  | refused  | [[kaya.review.layer.labeled_failures]]                                                                            |

## Properties

| id                                   | kind | derives_from                              | generator                          | predicate                                        |
|--------------------------------------|------|-------------------------------------------|------------------------------------|--------------------------------------------------|
| wasm_check_succeeds                  | unit | [[kaya.review.layer.independent_core]]    | `cargo check wasm32-unknown-unknown` | `check ⇒ compiles with no feature toggles or cfg stubs` |
| wrapper_carries_no_analysis          | unit | [[kaya.review.layer.independent_core]]    | `wrapper_module_scan()`            | `read ⇒ analysis helpers live only in the crate`  |
| clear_document_reports_exact_metrics | unit | [[kaya.review.layer.ari_formula]]         | `plain_thirteen_word_document()`   | `run ⇒ exact letters/words/sentences/reading time, grade 3, rank clear, no flags` |
| negative_raw_score_clamps_to_zero    | unit | [[kaya.review.layer.ari_formula]]         | `short_common_words_document()`    | `run ⇒ grade 0 ∧ rank clear`                      |
| hard_and_very_hard_tiers_counted     | unit | [[kaya.review.layer.sentence_tier_guard]] | `tiered_letter_density_sentences()` | `run ⇒ hard_sentences=1 ∧ very_hard_sentences=1 ∧ rank very-hard` |
| short_letter_heavy_sentence_unflagged | unit | [[kaya.review.layer.sentence_tier_guard]] | `ten_word_fourteen_letter_sentence()` | `run ⇒ both tier counts stay 0`                |
| markdown_scaffolding_ignored         | unit | [[kaya.review.layer.prose_only_counting]] | `document_with_code_and_links()`   | `run ⇒ prose-only letters/words/sentences ∧ grade 0 ∧ rank clear` |
| spanish_document_grades_correctly    | unit | [[kaya.review.layer.language_profiles]]   | `spanish_accents_document()`       | `run ⇒ accents count as letters ∧ ¡¿ do not break segmentation ∧ language es` |
| detection_follows_dominant_stopwords | unit | [[kaya.review.layer.deterministic_detection]] | `stopword_contrasted_documents()` | `run ⇒ es-heavy resolves es ∧ en-heavy resolves en ∧ tie resolves en` |
| explicit_selection_overrides_detection | unit | [[kaya.review.layer.deterministic_detection]] | `spanish_document_forced_en()`  | `run ⇒ language en ∧ no detection`                |
| unknown_language_refused             | unit | [[kaya.review.layer.language_profiles]]   | `foreign_language_code()`          | `call ⇒ refusal unsupported-language naming the code` |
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
