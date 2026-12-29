# Spec Delta

## Purpose

`kaya-review` grows a hierarchy: the report carries the document, its
paragraphs, and every sentence's formula drivers, advisory findings, and
mechanical fixes — so a researcher learns which paragraph drags the
document, which sentence is hard, why it grades that way, and what
mechanical change moves the number, all deterministically.

## MODIFIED Requirements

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

#### Scenario: The envelope mirrors the extended report fields

- **WHEN** any review succeeds
- **THEN** the data carries exactly `document`, the nine shipped names,
  `paragraphs`, `findings`, `suggestions`, `divergence`, nothing else

#### Scenario: The shipped metrics are unchanged by the hierarchy

- **WHEN** the shipped thirteen-word Spanish document is reviewed with
  `--language es`
- **THEN** the nine shipped fields report exactly the shipped values
  (words 13, sentences 3, letters 61, reading_time_seconds 4, grade 3,
  rank `clear`, 0 hard, 0 very-hard, `language` "es")

## ADDED Requirements

### Requirement: Paragraph hierarchy with pure rollups

Paragraphs SHALL be the blank-line-delimited blocks of the stripped prose:
a line empty after trimming ends a paragraph, consecutive blanks collapse,
a collapsed fenced block's single empty line ends a paragraph. Each
paragraph SHALL carry the shipped count metrics and grade at its own
level; grades SHALL be level-local. Document counts SHALL be the shipped
whole-prose semantics; when every sentence fragment terminates within
its paragraph, they equal the exact sums of the paragraph values, and a
fragment spanning paragraphs (an unterminated paragraph) keeps the
document's shipped count while the paragraph values show the split.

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

- **WHEN** a hard sentence of two comma-separated halves grades 12 and 5
  around its comma
- **THEN** the suggestion splits after the comma's word, from `hard`,
  to `moderate` and `clear`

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
- **THEN** simplify-word suggestions name `extraordinarily` (16),
  `infrastructure` (14), `deteriorated` (12), `complicated` (11), in
  that order, and no other kind

### Requirement: Document-paragraph divergence note

When the document grade is 9 or lower and some paragraph grades 10 or
higher, or the document grade is 10 or higher while every paragraph
grades 9 or lower, the report SHALL carry a `DivergenceNote` with
`document_grade` and the opposing `paragraph_indices` +
`paragraph_grades`. Otherwise `divergence` SHALL be absent.

#### Scenario: A clear document averaging out a hard paragraph is named

- **WHEN** a document grades 7 while one of its paragraphs grades 13
- **THEN** divergence is present with document_grade 7 and that
  paragraph's index and grade

#### Scenario: Concordance carries no note

- **WHEN** the document and every paragraph fall on the same side of the
  9/10 boundary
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
