# Proposal: add-update-check

Notify installed kaya users when a newer kaya release exists on crates.io,
using the fleet-standard `genesis::update_check` mechanism (feature
`update-check`).

## Why

kaya is a published crates.io binary (kaya-vibes 0.4.1) distributed beyond
this repository — the parent charly repo's packaging flows
(`homebrew-charly`, `scoop-charly`) carry it to homebrew and scoop users.
Users of a CLI whose core value
is "the record a project already produces" have no signal that their
compiler is stale except a failing command. Every other fleet CLI that
ships update notifications uses `genesis::update_check` (wai enables the
feature; genesis-2ex defines the contract).

The mechanism's contract already handles the risks that make this scary:
**fail-silent** (any error degrades to `None`, never panics, never blocks —
2s connect / 5s total), **cached-passive** (one fetch per 7-day TTL,
cached at `<cache>/genesis/update-check/kaya-vibes.json`), and **CI-aware**
(non-empty `CI`/`GITHUB_ACTIONS`/`TF_BUILD` disables it). No user-facing
error output is possible by construction.

## What Changes

- Enable the `update-check` feature on the existing `genesis-vibes`
  dependency.
- Call `genesis::update_check::check("kaya-vibes", …)` once at startup,
  after the version-json pre-parse and before dispatch; a newer version
  adds one stderr line ("kaya 0.4.2 available — …"), never touching the
  stdout envelope.
- Opt-out: the mechanism's own skip switches (`GENESIS_NO_UPDATE_CHECK`
  and the CI variables) plus a `KAYA_UPDATE_CHECK=0` kaya-side escape
  hatch; `GENESIS_UPDATE_CHECK_DEBUG=1` stays available as a diagnostic
  (one stderr line per skip/failure), distinct from opt-out.

## Blast Radius

stdout is byte-identical in every case (the contract forbids stdout
output), so machine consumers of envelopes are unaffected by construction.
Exit codes unchanged. The only observable delta is one stderr line for
interactive users running an outdated binary.

## Out of Scope

- Auto-update, download, or install flows.
- Homebrew/scoop channel logic (the existing scripts keep owning releases).
- Any change to envelope content acknowledging the check (meta stays as-is).

## Sequencing

Lands on the `kaya-cli` capability skeleton created by
`add-usage-suggestions`; apply that change first. Otherwise independent of
the batch (no shared code with fs/git/dedup/doctor).
