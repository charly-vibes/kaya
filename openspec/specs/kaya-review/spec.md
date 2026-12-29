# kaya-review Specification

## Purpose
`kaya-review` is the standalone text-review capability: it analyzes one
markdown/text document and reports deterministic readability metrics with
an overall rank, so researchers can assess the prose of the documents
around their research record without leaving the CLI — and any other
tool (or a browser, via wasm) can run the identical analysis.

## Requirements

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

The core's public surface SHALL be `review(&str, Language) -> ReviewReport`.
`ReviewReport` SHALL carry the nine shipped fields with unchanged meanings
and values — `letters`, `words`, `sentences`, `reading_time_seconds`,
`grade`, `rank`, `hard_sentences`, `very_hard_sentences` (u64 except
rank), `language` (en, es) — plus `paragraphs` (Vec<ParagraphReport>),
`findings` (Vec<CheckFinding>), `suggestions` (Vec<Suggestion>), and
`divergence` (Option<DivergenceNote>). The CLI envelope data key set
SHALL be exactly `document`, the nine shipped names, `paragraphs`,
`findings`, `suggestions`, `divergence`.

#### Scenario: The envelope mirrors the report fields

- **WHEN** any review succeeds
- **THEN** the data carries exactly `document`, the nine shipped names,
  `paragraphs`, `findings`, `suggestions`, `divergence`, nothing else

#### Scenario: The shipped metrics are unchanged by the hierarchy

- **WHEN** the shipped thirteen-word Spanish document is reviewed with
  `--language es`
- **THEN** the nine shipped fields report exactly the shipped values
  (words 13, sentences 3, letters 61, reading_time_seconds 4, grade 3,
  rank `clear`, 0 hard, 0 very-hard, `language` "es")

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

### Requirement: Paragraph hierarchy with pure rollups

Paragraphs SHALL be the blank-line-delimited blocks of the stripped
prose: a line empty after trimming ends a paragraph; consecutive blanks
collapse; a collapsed fenced block ends one. Each paragraph SHALL carry
the shipped count metrics and a level-local grade. Document counts SHALL
keep the shipped whole-prose semantics, equaling the paragraph sums
whenever every fragment terminates within its paragraph.

#### Scenario: The paragraph report carries the level's fields

- **WHEN** any paragraph report is produced
- **THEN** it carries exactly `index`, `letters`, `words`, `sentences`,
  `grade`, `rank`, `hard_sentences`, `very_hard_sentences`, and
  `sentence_reports` (Vec<SentenceReport>)

#### Scenario: Counts roll up exactly

- **WHEN** a three-paragraph document is reviewed
- **THEN** document letters, words, sentences, and tier counts equal the
  paragraph sums, and paragraph letters, words, sentences equal the
  sentence sums

#### Scenario: Paragraph grades are level-local

- **WHEN** one paragraph holds a single 30-word 5-letter sentence and
  another holds nine 3-word 5-letter sentences
- **THEN** the first paragraph grades harder than the second, and the
  document grade is the whole-prose formula, not either paragraph's

#### Scenario: A collapsed fence ends a paragraph

- **WHEN** a fenced code block separates two prose paragraphs
- **THEN** the block's single empty line ends the paragraph

### Requirement: Sentence detail fields

Each `SentenceReport` SHALL carry `index` (paragraph-local, 0-based),
`words`, `letters`, `grade`, `rank`, `flagged` (none | hard | very_hard),
`raw` (f64, pre-clamp), and `clamped` (bool). A zero-word sentence SHALL
report raw 0 and grade 0.

#### Scenario: The negative clamp is reported, not hidden

- **WHEN** a sentence's raw score is negative
- **THEN** it reports `clamped: true` with the negative raw and grade 0

### Requirement: Formula drivers

Each `SentenceReport` SHALL carry `drivers`: `letters_per_word`,
`words_per_sentence` (its word count), and `dominant` —
`letters_per_word` when `4.71·letters_per_word ≥ 0.5·words_per_sentence`,
else `words_per_sentence`.

#### Scenario: Drivers report the formula's own inputs

- **WHEN** the sentence `The extraordinarily complicated infrastructure
  unfortunately deteriorated.` (6 words, 68 letters) is reviewed
- **THEN** it reports raw `4.71·(68/6) + 0.5·6 − 21.43 = 34.95`, grade
  35, rank `very-hard`, dominant `letters_per_word`

### Requirement: Split candidate ordering

For every sentence grading 10 or higher at sentences=1, candidate split
gaps SHALL be, in order: gaps immediately after a token ending in `,` `;`
`:` or `—`; then gaps immediately before a conjunction from `and, but,
or, so, yet, for, nor`; if neither kind exists, every inter-word gap.

#### Scenario: Without punctuation or conjunctions, every gap is a candidate

- **WHEN** a flagged sentence contains no comma, semicolon, colon, em
  dash, or pinned conjunction
- **THEN** all inter-word gaps are candidates

### Requirement: Split selection and measured effect

Each candidate gap g splits the sentence into left tokens 1..=g and right
tokens g+1..=n, each half graded at sentences=1. The chosen gap SHALL
minimize `max(left grade, right grade)`; ties SHALL resolve to the
smallest gap. A `split-sentence` suggestion SHALL be emitted only when
that maximum is strictly below the sentence's grade, carrying
`paragraph_index`, `sentence_index`, `after_word` (1-based), the `from`
rank and the left/right `to` ranks. Otherwise no suggestion.

#### Scenario: A punctuation gap wins when it is best

- **WHEN** a hard sentence of two comma-separated four-word halves of
  six-letter words grades 11, and each half grades 9
- **THEN** the suggestion splits after the comma's word, from `hard`,
  to `moderate` and `moderate`

#### Scenario: No improving candidate emits nothing

- **WHEN** every candidate split leaves the maximum at or above the
  sentence's grade
- **THEN** no split suggestion is emitted

### Requirement: Word-candidate suggestions

When a flagged sentence's dominant driver is `letters_per_word`, the core
SHALL emit one `simplify-word` suggestion per distinct word of 5 or more
letters, ordered longest first then first occurrence, carrying the word
and its letter count. No replacements are suggested.

#### Scenario: Longest words are named as candidates

- **WHEN** the sentence `The extraordinarily complicated infrastructure
  unfortunately deteriorated.` grades very-hard
- **THEN** simplify-word suggestions name `extraordinarily` (15),
  `infrastructure` (14), `unfortunately` (13), `deteriorated` (12),
  `complicated` (11), in that order, and no other kind

### Requirement: Document-paragraph divergence note

When the document grade is 9 or lower and some paragraph grades 10 or
higher, the report SHALL carry a `DivergenceNote` with `document_grade`
and that paragraph's `paragraph_indices` + `paragraph_grades`.
Otherwise `divergence` SHALL be absent. The drafted reverse direction
is arithmetically unreachable (the document raw score is a weighted
average of paragraph raw scores — see design) and was dropped, not kept
dead.

#### Scenario: A clear document averaging out a hard paragraph is named

- **WHEN** a document grades 8 while one of its paragraphs grades 13
- **THEN** divergence is present with document_grade 8 and that
  paragraph's index and grade

#### Scenario: Concordance carries no note

- **WHEN** the document and every paragraph fall on the same side of the
  9/10 boundary — including a hard document whose every paragraph is
  also hard
- **THEN** divergence is absent

### Requirement: Adverb detection

A finding `adverb` SHALL exist for each token ending in `ly` with length
at least 5 that is not in `early, holy, lonely, only, ugly`.

#### Scenario: Adverb rule and exceptions

- **WHEN** a sentence contains `quickly`, `only`, and `early`
- **THEN** exactly one adverb finding exists (`quickly`) and none for
  `only` or `early`

### Requirement: Qualifier and intensifier detection

A finding `qualifier` SHALL exist for each token in `quite, rather,
fairly, somewhat, slightly, mostly, largely, generally, apparently,
seemingly`; a finding `intensifier` for each token in `very, extremely,
incredibly, highly, deeply, strongly, severely, utterly, totally,
absolutely`.

#### Scenario: Disjoint lists never double-flag one word

- **WHEN** the word `very` occurs
- **THEN** exactly one intensifier finding exists and no qualifier
  finding exists for it

### Requirement: Weak-verb detection

A finding `weak-verb` SHALL exist for each token in `am, is, are, was,
were, be, been, being, has, have, had`.

#### Scenario: Weak verbs are named

- **WHEN** a sentence contains `is` and `had`
- **THEN** two weak-verb findings exist naming them

### Requirement: Filler detection

A finding `filler` SHALL exist for each two-token sequence `there is`,
`there are`, `there was`, `there were`, `it is`, `it was`, `that is`,
`this is`, naming the first token of the pair.

#### Scenario: Filler sequences are named by their first token

- **WHEN** a sentence contains `there is` and `it was`
- **THEN** filler findings name `there` and `it`

### Requirement: Hidden-action detection

A finding `hidden-action` SHALL exist for each token of length at least 6
ending in `tion`, `ment`, `ance`, `ence`, or `ity`.

#### Scenario: Length floor applies

- **WHEN** a sentence contains `generation` (length 10) and `unity`
  (length 5)
- **THEN** a hidden-action finding exists for `generation` and none for
  `unity`

### Requirement: Negative-indirect detection

A finding `negative-indirect` SHALL exist for each token in `no, not,
never, nothing, nobody, none, neither, nor, cannot, don't, doesn't,
didn't, won't, wouldn't, couldn't, shouldn't, isn't, aren't, wasn't,
weren't`.

#### Scenario: Negations are named

- **WHEN** a sentence contains `not` and `couldn't`
- **THEN** two negative-indirect findings exist naming them

### Requirement: Complex-word detection

A word's syllable count SHALL be its lowercase vowel-group runs
(`aeiouy`), minus one when it ends in a silent `e` (length > 2, final `e`
after a consonant), minimum 1. A finding `complex-word` SHALL exist for
each token with syllable count at least 4.

#### Scenario: Syllable rule with silent-e subtraction

- **WHEN** a sentence contains `generation` (groups e,e,a,io → 4) and
  `note` (groups o,e minus silent e → 1)
- **THEN** a complex-word finding exists for `generation` and none for
  `note`

### Requirement: Passive-voice detection

A finding `passive-voice` SHALL exist for each token from `am, is, are,
was, were, be, been, being` followed within the next two tokens by a
token ending in `ed` or in the irregular participle list `born, built,
bought, brought, caught, chosen, done, driven, eaten, fallen, felt,
found, given, gone, heard, held, kept, known, left, lost, made, met,
paid, put, read, said, seen, sent, set, sold, spent, taken, taught,
told, written`. The finding names the be-verb token.

#### Scenario: Adjacent and one-apart passives fire

- **WHEN** a sentence contains `was taken` (adjacent) and `was hastily
  taken` (one word apart) and `was not yet finished` (two words apart)
- **THEN** passive-voice findings name `was` for the first two and none
  exists for the third — the window is one and two tokens away, not
  three

### Requirement: Findings and suggestions coordinates

`findings` SHALL be one flat list ordered by paragraph index, then
sentence index, then word index, then check kind; each sentence's
`findings` SHALL reference the flat indices belonging to it.
`suggestions` SHALL be ordered by paragraph index, then sentence index,
then kind.

#### Scenario: Coordinates are ordered and referenceable

- **WHEN** a multi-paragraph document produces findings in several
  sentences
- **THEN** the flat list is ordered as specified and every sentence-level
  reference resolves to a flat finding carrying that sentence's
  coordinates
