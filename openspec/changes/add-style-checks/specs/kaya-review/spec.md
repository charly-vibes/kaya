# Spec Delta

## ADDED Requirements

### Requirement: Punctuation hygiene checks

The reviewer SHALL flag, per document: runs of two or more identical
sentence marks (`!!`, `??`, `..`) — mixed runs (`?!`) do not flag; a
space immediately before `,` `;` `:` `!` `?`; two consecutive spaces
between words within a line; and any pair type among `( )`, `[ ]`, `{ }`,
straight quotes, and smart quote pairs whose marks do not pair evenly.
Every hit SHALL appear in the report's `flags` collection with its check
name and location.

#### Scenario: Repeated identical marks flag, mixed runs do not

- **WHEN** a document contains `No!!` and `Really?!`
- **THEN** the `!!` run flags as `repeated-punctuation`; the `?!` run
  does not

#### Scenario: Unpaired marks flag per pair type

- **WHEN** a document contains one `(` and two `)`, and one `“` with its
  `”`
- **THEN** exactly one `unpaired-marks` flag names the parentheses pair;
  the smart quotes do not flag

### Requirement: Spacing checks

The reviewer SHALL flag a space immediately before a comma, semicolon,
colon, exclamation mark, or question mark, and two consecutive spaces
between words inside a line. Missing space after sentence punctuation
SHALL NOT flag — abbreviations (`Dr.`) make it untrustworthy without
part-of-speech context.

#### Scenario: Space before punctuation and double spaces flag

- **WHEN** a document contains `fin de semana ,pero` and `dos  espacios`
- **THEN** both flag — `space-before-punctuation` for the comma, and
  `double-space` for the pair

### Requirement: Serial comma as an opt-in convention check

In a comma-separated series of three or more terms closed by a single
conjunction, the reviewer SHALL report a missing comma before the
conjunction — only when the check is enabled, because it is a house
style convention (Strunk rule 2 mandates it; other houses omit it). The
check SHALL ship disabled.

#### Scenario: A missing serial comma flags only when enabled

- **WHEN** a document contains `rojo, blanco y azul`
- **THEN** with the check disabled nothing flags; with it enabled, one
  `serial-comma` flag names the series

### Requirement: Misuse lookup with per-profile data

Each language profile SHALL carry a misuse lookup — phrase → suggested
replacement — seeded for `en` from Strunk's misused-expressions lexicon
merged with the mapped engine's hidden-action replacements (for example
"the fact that", "in many cases", "achieve completion of" → "complete").
Review SHALL flag every occurrence of a lookup phrase in the stripped
prose with its replacement; the lookup is profile-shaped, so the `es`
data lands with the `es` profile in a later delta.

#### Scenario: A lookup phrase flags with its replacement

- **WHEN** a document contains "due to the fact that the rooms were
  poorly ventilated"
- **THEN** each listed phrase hit flags with its suggested replacement —
  "due to" as adverbial misuse and "the fact that" as wordiness

#### Scenario: The lookup is profile data, not core logic

- **WHEN** the `es` profile ships without lookup data
- **THEN** the check runs and finds nothing — the engine changes
  nothing; only profile data grows

### Requirement: Deferred checks stay deferred

Checks needing part-of-speech context — comma splice, sentence
fragments, dangling participles, confusion sets — and the judgment
principles (paragraph topics, loose sentences, parallelism, related
words together, emphasis placement) SHALL NOT ship in this delta. The
hemingwayapp nine-check battery (passive voice, adverbs, qualifiers,
intensifiers, weak-verb use, fillers, hidden actions, negative/indirect,
complex words) remains a separate follow-up.

#### Scenario: The report carries no POS-dependent flags

- **WHEN** any document is reviewed
- **THEN** no flag names a comma splice, a fragment, a dangling
  participle, or a confusion set — none of those checks exist yet
