# Tasks: add-style-checks

Red→green per check; applies after `add-review-command` archives (needs
the crate, profiles, extraction, and binding infrastructure).

Tickets: kaya-vfh (flags + higiene), kaya-7g3 (serial-comma),
kaya-xz4 (misuse-lookup), kaya-0ek (bindings/PR).

## 1. Red — failing tests first

- [ ] 1.1 Crate unit tests: `repeated-punctuation` (identical run flags,
      `?!` does not), `space-before-punctuation`, `double-space`,
      `unpaired-marks` per pair type (straight, smart, brackets, braces),
      `serial-comma` (disabled by default; enabled flags the series),
      misuse lookup (en phrases flag with replacements; empty profile
      data finds nothing), `flags` collection shape (name + byte offset).
- [ ] 1.2 CLI tests: envelope mirrors `flags`; metrics unchanged.

## 2. Green — implement

- [ ] 2.1 Hygiene checks in the core (repeated marks, spacing, pairing).
- [ ] 2.2 `serial-comma` detection with the enable switch.
- [ ] 2.3 Misuse lookup: profile-data shape + `en` seed (Strunk V ×
      engine hidden-action merges).
- [ ] 2.4 `ReviewReport.flags` + envelope mapping; README/CHANGELOG.

## 3. Bindings, docs, ship

- [ ] 3.1 `.espectacular` bindings per scenario; `ah check` green.
- [ ] 3.2 `just lint && just test` green; `just wasm-check` untouched;
      PR.
