# Spec Delta

## Purpose

`kaya-review` is the standalone text-review capability: it reads one
markdown/text document and reports deterministic readability metrics with
an overall rank, so researchers can assess the prose of the documents
around their research record without leaving the CLI.

## ADDED Requirements

### Requirement: Independent, wasm-portable core

The analysis SHALL live in the `kaya-review` crate as pure functions over
text: `review(&str, Language) -> ReviewReport` plus the extraction and
scoring helpers — no filesystem, network, ledger, or clock access, and
zero crate dependencies. The crate SHALL compile for
`wasm32-unknown-unknown`. The CLI command SHALL be a thin wrapper: file
read, core call, envelope mapping — nothing more.

#### Scenario: The core compiles for wasm32-unknown-unknown

- **WHEN** `cargo check -p kaya-review --target wasm32-unknown-unknown`
  runs (wired into CI via the `wasm-check` just recipe)
- **THEN** the check succeeds without feature toggles or cfg stubs

#### Scenario: The CLI wrapper carries no analysis logic

- **WHEN** the CLI command module is read
- **THEN** it contains only file reading, core invocation, and envelope
  mapping — every counting, scoring, and segmentation helper lives in
  the `kaya-review` crate

### Requirement: English and Spanish with an extensibility contract

The core SHALL ship English and Spanish language profiles and SHALL
resolve each review to one of them: explicit selection always wins; the
default `auto` scores the document's lowercased words against each
profile's stopword set and picks the higher scorer, with ties and
signal-less documents defaulting to English — a documented rule. The
resolved language SHALL appear as `language` in the report. The metric
itself is language-agnostic: letters count every alphanumeric character
(accents included), and sentence terminators `. ! ? …` serve both
languages, so a profile carries stopword detection and future
lexical-check hooks — never a different formula. Adding a language SHALL
be one `Language` variant plus one profile entry and its tests. The core
API SHALL refuse an unknown language code with the labeled failure
`unsupported-language`, naming the code.

#### Scenario: A Spanish document grades correctly

- **WHEN** a Spanish document with accented words and inverted
  punctuation (`¡Hola! … ¿Qué es esto?`) is reviewed
- **THEN** accents count as letters, the inverted marks do not break
  segmentation, and the envelope reports the exact prose metrics and
  `language: "es"`

#### Scenario: Detection follows the dominant stopword set

- **WHEN** a document whose words are predominantly Spanish stopwords
  (el, la, y, que…) is reviewed with the default `auto`
- **THEN** the report resolves `language: "es"`; a document with a
  higher English stopword count resolves `"en"`; a tie or a
  signal-less document resolves `"en"` per the documented default

#### Scenario: Explicit selection overrides detection

- **WHEN** a Spanish-heavy document is reviewed with `--language en`
- **THEN** the report resolves `language: "en"` — no detection runs

#### Scenario: An unknown language code is refused

- **WHEN** the core API is asked for a language code it does not ship
  (for example `fr`)
- **THEN** it refuses with the labeled failure `unsupported-language`,
  naming the code

### Requirement: Markdown-aware prose extraction

Review SHALL analyze prose only. Fenced code blocks (```-delimited lines)
SHALL be dropped wholesale; inline code spans (backtick pairs) SHALL drop
their content; `](url)` link and image targets SHALL drop the URL while
the bracketed text survives. What remains is the only input to counting.

#### Scenario: Code fences, inline code, and link targets do not skew metrics

- **WHEN** a document mixes prose sentences with a fenced code block, an
  inline code span, and a markdown link
- **THEN** the reported letters, words, and sentences count the prose
  only — the code block, the span's content, and the link URL contribute
  nothing

### Requirement: Deterministic readability grade and rank

Review SHALL report `letters` (alphanumeric characters), `words`,
`sentences` (split on `. ! ? …`, with a trailing unterminated fragment
counting as one sentence), `reading_time_seconds` = ceil(words/250·60),
`grade` = max(round(4.71·letters/words + 0.5·words/sentences − 21.43), 0),
and `rank` banded clear ≤6 / moderate 7–9 / hard 10–12 / very-hard ≥13 —
in one `review` envelope. An empty or letterless document SHALL grade 0
rather than divide by zero.

#### Scenario: A clear document reports exact metrics and a low rank

- **WHEN** a document of thirteen short words in three sentences is
  reviewed
- **THEN** the envelope reports the exact letters/words/sentences/reading
  time, grade 3, rank `clear`, and no flagged sentences

#### Scenario: A negative raw score clamps to grade 0

- **WHEN** a document's letters, words, and sentences yield a raw ARI
  below zero (short common words, many sentences)
- **THEN** the grade reports 0 and the rank reports `clear`

### Requirement: Per-sentence tiers behind the minimum-words guard

Review SHALL flag sentences in two separate, non-cumulative tiers: a
sentence whose per-sentence grade (letters, words, sentences=1) reaches
14 is very-hard, one reaching 10 (below 14) is hard. A sentence shorter
than 14 words SHALL never be flagged, regardless of letter density.

#### Scenario: Hard and very-hard sentences are counted in separate tiers

- **WHEN** a document contains one 15-word sentence of 5-letter words and
  one 20-word sentence of 14-letter words
- **THEN** the envelope reports exactly one hard sentence and exactly one
  very-hard sentence, and the document's rank reflects the very-hard band

#### Scenario: A short letter-heavy sentence is never flagged

- **WHEN** a document contains a 10-word sentence of 14-letter words
- **THEN** no tier flags that sentence — the minimum-words guard applies
  before grading

### Requirement: Labeled failures for unreadable inputs

Review SHALL refuse an absent document with the labeled failure
`missing-document` (exit 1, error envelope), naming the path. A document
that exists but cannot be read (non-UTF-8, I/O error) SHALL refuse with
`document-io`, also naming the path.

#### Scenario: An absent document refuses as missing-document

- **WHEN** `kaya review nope.md` runs in a directory without that file
- **THEN** the command exits 1 with an error envelope whose label is
  `missing-document` and whose message names `nope.md`
