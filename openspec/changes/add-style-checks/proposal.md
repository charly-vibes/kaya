# Proposal: add-style-checks

## Why

The kaya-review capability ships readability metrics (ARI grade, rank
bands, per-sentence tiers) but no style rules. Two style books in the
user's inbox describe the rules a reviewer should know — Strunk's
*The Elements of Style* (1918 text, 2011 revision: eight usage rules,
ten composition principles, a misuse lexicon) and Gordon's *The New
Well-Tempered Sentence* (1993: a punctuation handbook) — and a review of
both against the mapped hemingwayapp.com engine shows most of Strunk's
composition principles are already planned, while Gordon's punctuation
mechanics and several Strunk usage rules are missing entirely and are
mechanically checkable without POS tagging.

## What Changes

- **New checks (language-agnostic, no profile data needed)** — same
  engine, kaya-review crate:
  - `repeated-punctuation`: a run of two or more identical sentence
    marks (`!!`, `??`, `..`) flags; mixed runs (`?!`) do not.
  - `space-before-punctuation`: a space immediately before `,` `;` `:`
    `!` `?` flags.
  - `double-space`: two spaces between words inside a line flag.
  - `unpaired-marks`: odd counts of `(` `)`, `[` `]`, `{` `}`, straight
    quotes, and smart quote pairs flag, per pair type.
- **New check (profile data)**:
  - `serial-comma`: in a comma-separated series of three or more terms
    with a single conjunction (Strunk rule 2), a missing comma before
    the conjunction flags — off by default, because it is a house style
    convention, not an error (Strunk mandates it; other houses do not).
- **New check (English profile data)**:
  - `misuse-lookup`: a phrase-lookup list seeded from Strunk section V
    ("the fact that", "in many cases", "due to" as adverbial, "certainly"
    as mannerism, "character" as wordiness, "claim" for declare…) merged
    with the mapped engine's hidden-action replacements ("achieve
    completion of" → "complete"); each hit flags with the suggested
    replacement. Spanish data lands with the `es` profile in a later
    delta — the lookup is profile-shaped from day one.
- **Deferred, recorded with reasons** — Strunk rules needing parsing
  beyond lexical+adjacency heuristics: comma splice (rule 5), sentence
  fragments (rule 6), dangling participial phrases (rule 7), and the
  judgment principles (paragraph topics, loose sentences, parallelism,
  related words, emphasis placement — rules 9, 10, 14–16, 18). Confusion
  sets (its/it's, their/there/they're) defer too: choosing needs part-of-
  speech context this engine deliberately lacks. The hemingwayapp nine
  lexical checks (passive voice, adverbs, qualifiers, intensifiers,
  weak-verb use, fillers, hidden actions, negative/indirect, complex
  words) remain their own follow-up — passive voice and negative/indirect
  are Strunk rules 11–12 mechanized and stay in that batch.
- Ordering dependency: applies on top of `add-review-command` (needs the
  crate, the language profiles, the prose extraction, and the scenario
  binding infrastructure it deploys).

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `kaya-review`: ADDED requirements — four language-agnostic hygiene
  checks, the serial-comma convention check, the misuse lookup with its
  per-profile data shape, and the check-report surface (where flags
  appear in `ReviewReport` and the envelope).

## Impact

- Specs: `kaya-review` MODIFIED by this follow-up once
  `add-review-command` archives (until then both are ADDED requirements
  against the same unborn capability — apply in order).
- Code: `kaya-review` crate gains the check modules and profile-data
  lookup; `ReviewReport` gains a `flags` collection; the CLI envelope
  mirrors it; contract tests per scenario bound in `.espectacular`.
- Sources: Strunk rules 1–8 (usage), 11–13 (composition, confirming the
  deferred batch), V (misuse lexicon); Gordon chapters on period/
  abbreviations, comma, apostrophe (pairing and placement mechanics).
