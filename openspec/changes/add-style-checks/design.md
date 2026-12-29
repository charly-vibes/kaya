# Design

## Context

`add-review-command` deploys the kaya-review crate (pure functions,
zero dependencies, language profiles, prose extraction, ARI metrics,
wasm gate) — this change builds on those primitives, which is why it
applies after it. The rule sources are two books from the user's inbox:
Strunk's *The Elements of Style* (usage rules 1–8, composition
principles 9–18, misuse lexicon in section V) and Gordon's *The New
Well-Tempered Sentence* (punctuation chapters). The mapped
hemingwayapp.com engine already mechanizes Strunk 11–13 as its passive-
voice / negative-indirect / needless-words battery — that stays the
separate lexical-checks follow-up already recorded in
`add-review-command`'s proposal.

## Goals / Non-Goals

**Goals:**

- Add every book rule that is mechanically checkable with this engine's
  lexical + adjacency model — no POS tagger, no new dependency, wasm
  gate untouched.
- Keep rule data where it belongs: language-agnostic mechanics in the
  core, lexicons inside language profiles.

**Non-Goals:**

- POS-dependent checks (comma splice, fragments, dangling participles,
  confusion sets) — deferred with reasons in the spec, not silently
  dropped.
- The nine-check hemingwayapp battery — separate follow-up.
- Line-end word division (Strunk rule 8): a rendering concern, void for
  markdown/plain text.

## Decisions

- **Hygiene checks live in the core, not profiles**: repeated marks,
  spacing, and pair evenness are script-independent mechanics — the same
  rule serves every future profile. Only lexicons are profile data.
- **`serial-comma` ships disabled**: Strunk rule 2 is a convention, not
  an error — both house styles exist. The check detects the series
  pattern (three-plus comma-separated terms, single conjunction); the
  flag only fires when enabled.
- **Misuse lookup is phrase-exact, no POS**: Strunk's section V entries
  that need sentence context (verb choices like claim/declare) stay out;
  only fixed phrases enter the list. Merging with the mapped engine's
  222 hidden-action replacements gives the list a proven seed.
- **Missing-space-after never ships here**: `Dr. Smith` would flag; a
  trustworthy version needs abbreviation-aware segmentation, which the
  counting rules explicitly refuse (decimals and abbreviations split —
  recorded limitation). Better absent than noisy.
- **`ReviewReport` grows a `flags` collection**: additive; metrics stay
  untouched. Each flag carries its check name and a byte-offset location
  in the stripped prose.

## Risks / Trade-offs

- False positives in paired-mark detection with apostrophes doubling as
  single quotes: the straight-quote pairing rule treats every `'` as a
  potential opener — contractions in English prose will mispair. MVP
  posture: count and flag; refine with profile data later.
- The misuse list is opinionated by nature — it is Strunk's, and it says
  so. Hits are advisory flags, never auto-fixes.

## Open Questions

- None blocking; ordering dependency on `add-review-command` is the only
  gate.
