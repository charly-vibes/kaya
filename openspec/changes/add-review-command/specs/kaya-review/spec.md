# Spec Delta

## Purpose

`kaya-review` is the standalone text-review capability: it analyzes one
markdown/text document and reports deterministic readability metrics with
an overall rank, so researchers can assess the prose of the documents
around their research record without leaving the CLI — and any other
tool (or a browser, via wasm) can run the identical analysis.

## ADDED Requirements

### Requirement: Independent, wasm-portable core

The analysis SHALL live in the `kaya-review` crate as pure functions over
text — no filesystem, network, ledger, or clock access, and zero crate
dependencies. The crate SHALL compile for `wasm32-unknown-unknown`. The
CLI command SHALL be a thin wrapper: file read, core call, envelope
mapping — nothing more.

#### Scenario: The core compiles for wasm32-unknown-unknown

- **WHEN** `cargo check -p kaya-review --target wasm32-unknown-unknown`
  runs (wired into CI via the `wasm-check` just recipe)
- **THEN** the check succeeds without feature toggles or cfg stubs

#### Scenario: The CLI wrapper carries no analysis logic

- **WHEN** the CLI command module is read
- **THEN** it contains only file reading, core invocation, and envelope
  mapping — every counting, scoring, and segmentation helper lives in
  the `kaya-review` crate

### Requirement: The review report shape

The core's public surface SHALL be `review(&str, Language) ->
ReviewReport`, and `ReviewReport` SHALL carry exactly nine fields:
`letters` (u64), `words` (u64), `sentences` (u64),
`reading_time_seconds` (u64), `grade` (u64), `rank` (enum: clear,
moderate, hard, very-hard), `hard_sentences` (u64),
`very_hard_sentences` (u64), `language` (enum: en, es). The CLI envelope
SHALL mirror those fields by name.

#### Scenario: The envelope mirrors the report fields

- **WHEN** any review succeeds
- **THEN** the envelope's data carries exactly the nine `ReviewReport`
  field names plus the document path, and nothing else

### Requirement: Language profiles

The core SHALL ship exactly two language profiles, `en` (English) and
`es` (Spanish), identified by those codes, with disjoint stopword sets:

- `en`: the, an, and, or, but, of, to, in, on, for, with, is, are, was,
  were, be, this, that, it, as, at
- `es`: el, la, los, las, un, una, unos, unas, y, o, pero, de, del, en,
  con, por, para, es, son, que

The resolved language SHALL appear as `language` in the report.

#### Scenario: The stopword sets are disjoint

- **WHEN** the `en` and `es` stopword sets are compared
- **THEN** no word appears in both — every hit is a language signal,
  never a neutral one

### Requirement: Language resolution

Language resolution SHALL follow: explicit selection always wins; the
default `auto` runs detection on the stripped prose — tokens are the
prose's whitespace-delimited words, each trimmed of non-alphanumeric
characters at both edges and Unicode-lowercased, then matched by exact
equality against each profile's stopword set; the profile with the
higher hit count wins; equal scores (including zero hits in both sets)
resolve to `en`.

#### Scenario: A Spanish document grades correctly

- **WHEN** the document `¡Hola mundo! Esto es una prueba simple. ¿Son
  diez palabras justas aqui dentro?` is reviewed with `--language es`
- **THEN** accents count as letters, `¡` and `¿` do not break or create
  sentences, and the envelope reports `language: "es"` with the exact
  prose metrics the formula yields for that text

#### Scenario: Detection follows the dominant stopword set

- **WHEN** a document whose stripped-prose tokens yield more `es`-set
  hits than `en`-set hits is reviewed with the default `auto`
- **THEN** the report resolves `language: "es"`; a document with more
  `en`-set hits resolves `"en"`; equal scores — including zero hits in
  both sets — resolve `"en"` per the documented default

#### Scenario: Explicit selection overrides detection

- **WHEN** an es-heavy document is reviewed with `--language en`
- **THEN** the report resolves `language: "en"` — no detection runs

### Requirement: Language extensibility

The metric SHALL be language-agnostic: a profile carries its stopword
set and future lexical-check hooks — never a different formula or
different terminators. Adding a language SHALL be one `Language` variant
plus one profile entry (code, disjoint stopword set) and its tests. The
core API SHALL refuse an unknown language code with the labeled failure
`unsupported-language`, naming the code.

#### Scenario: An unknown language code is refused

- **WHEN** the core API is asked for a language code it does not ship
  (for example `fr`)
- **THEN** it refuses with the labeled failure `unsupported-language`,
  naming the code

### Requirement: Markdown-aware prose extraction

Review SHALL analyze prose only, and the stripped prose SHALL be the
only input to every metric. Three markdown constructs SHALL be removed
before counting: fenced code blocks (delimited by three-backtick fence
lines) wholesale; inline code spans' content; and link/image targets,
keeping the bracketed text.

#### Scenario: Code fences, inline code, and link targets do not skew metrics

- **WHEN** a document mixes prose sentences with a fenced code block, an
  inline code span, and a markdown link
- **THEN** the reported letters, words, and sentences count the prose
  only — the code block, the span's content, and the link URL contribute
  nothing

#### Scenario: Fence and span mechanics

- **WHEN** the stripped prose is built
- **THEN** a fence line is one whose first non-whitespace characters are
  three backticks, and both the opener and its matching closer drop; an
  inline span is the content between each even/odd backtick pair, and
  unpaired tail content after the last backtick drops with it; a link
  target is the `](target)` run through the matching closing
  parenthesis

#### Scenario: Headings, emphasis, tables, and HTML are not special-cased

- **WHEN** a document carries heading markers, emphasis markers, table
  pipes, or HTML tags
- **THEN** this delta strips none of them — they count as the prose they
  are

### Requirement: Segmentation and counting rules

On the stripped prose: `words` SHALL be the whitespace-delimited tokens,
keeping attached punctuation; `letters` SHALL be the alphanumeric
characters (accents included); `sentences` SHALL split on period,
exclamation mark, question mark, and ellipsis, with empty fragments
discarded (consecutive terminators act as one break) and a trailing
unterminated fragment counting as one sentence. This delta
special-cases nothing else — the scenarios pin the consequences.

#### Scenario: Attached punctuation stays in the token

- **WHEN** a document contains `mundo.` and `state-of-the-art`
- **THEN** each counts as one word — the first keeps its attached
  period, the second is a single hyphenated token

#### Scenario: A decimal number splits sentences

- **WHEN** a document contains a decimal number such as `3.14` inside a
  sentence
- **THEN** the period terminates a sentence — the text counts as two
  sentences, by design and by contract

### Requirement: Grade, rank, and reading time

`reading_time_seconds` SHALL be ceil(words/250·60). `grade` SHALL be
max(round-half-away-from-zero(4.71·letters/words + 0.5·words/sentences
− 21.43), 0), computed in f64. `rank` SHALL follow the bands clear ≤6 /
moderate 7–9 / hard 10–12 / very-hard ≥13. An empty or letterless
document SHALL grade 0 rather than divide by zero.

#### Scenario: A clear document reports exact metrics and a low rank

- **WHEN** the document `Hola mundo. Esto es una prueba simple. Son diez
  palabras justas aqui dentro.` is reviewed
- **THEN** the envelope reports exactly: words 13, sentences 3, letters
  61, reading_time_seconds 4, grade 3, rank `clear`,
  hard_sentences 0, very_hard_sentences 0

#### Scenario: A negative raw score clamps to grade 0

- **WHEN** a document's letters, words, and sentences yield a raw ARI
  below zero — for example `Mira esto. Guia util. Usa hoy.`
- **THEN** the grade reports 0 and the rank reports `clear`

### Requirement: Per-sentence tiers behind the minimum-words guard

Each sentence SHALL be graded with the same formula at sentences=1 and
flagged in two separate, non-cumulative tiers: a grade ≥14 flags
very-hard; a grade ≥10 and <14 flags hard. A sentence with fewer than
14 words SHALL never be flagged, regardless of letter density — the
guard applies before grading.

#### Scenario: Hard and very-hard sentences are counted in separate tiers

- **WHEN** a document contains one sentence of fifteen 5-letter words
  and one sentence of twenty 14-letter words
- **THEN** the envelope reports exactly one hard sentence and exactly one
  very-hard sentence — the very-hard sentence is not also counted as
  hard — and the document's rank reflects the very-hard band

#### Scenario: A short letter-heavy sentence is never flagged

- **WHEN** a document contains a sentence of ten 14-letter words
- **THEN** no tier flags that sentence — the minimum-words guard applies
  before grading

### Requirement: Labeled failures for unreadable inputs

Every labeled failure SHALL exit 1 with an error envelope. An absent
document SHALL refuse with `missing-document`, naming the path; a
document that exists but cannot be read (non-UTF-8, I/O error) SHALL
refuse with `document-io`, also naming the path.

#### Scenario: An absent document refuses as missing-document

- **WHEN** `kaya review nope.md` runs in a directory without that file
- **THEN** the command exits 1 with an error envelope whose label is
  `missing-document` and whose message names `nope.md`
