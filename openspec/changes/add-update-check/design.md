# Design: add-update-check

## Context

`genesis::update_check` (genesis-2ex) is feature-gated (`features =
["update-check"]` in the genesis-vibes dependency — wai's pin shows the
pattern: `genesis-vibes = { version = "0.15", features = ["update-check"] }`).
Binaries, not libs, notify: kaya calls `check` with its own crate name and
version; genesis never checks itself.

## Goals / Non-Goals

- Goal: one startup hook, one stderr line, zero stdout impact.
- Non-goal: any install/upgrade automation; release-channel logic.
- Non-goal: persisting any kaya state (the cache lives in genesis's cache
  dir, not `.kaya/`).

## Decisions

**Hook placement: after the version-json pre-parse, before `Cli::parse`.**
The pre-parse path (`genesis::cli::maybe_print_version_json`) must print its
envelope and exit before anything else runs; the check must not delay or
interleave with it. Placing the check after it but before dispatch keeps
`--version --json` fast and notification-free.

**stderr, never stdout, per the mechanism's own design.** kaya's only change
is ordering; the fail-silent contract means no error handling is added.

**Feature-gated dependency.** The `update-check` feature pulls the HTTP
fetch machinery; kaya's core surface does not grow. Tests that must not
depend on network state run with the cache pre-seeded or the CI env var set
(both disable/redirect the check deterministically).

## Risks / Trade-offs

- A user behind a captive portal sees a bounded (≤5s total) silent delay at
  worst, once per TTL — the contract's 2s/5s caps and the CI opt-out bound
  the annoyance.
- Tests must ensure the mechanism never writes to stdout — the byte-identity
  scenario is the guard.

## Migration Plan

1. Red: byte-identity test (envelope bytes identical with `CI=1` vs a
   seeded cache claiming a newer version) + stderr-line test with a seeded
   cache. Tests redirect the cache root per-test via `XDG_CACHE_HOME`
   (genesis resolves `<cache>/genesis/update-check/<crate>.json` under it)
   into a tempdir.
2. Green: enable the feature, add the hook + `KAYA_UPDATE_CHECK=0` opt-out.
3. Verify: full `cargo test`, `ah check --run-tests`, strict validate.
