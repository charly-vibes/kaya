# Proposal: add-genesis-fs-hardening

Adopt `genesis::fs` — the fleet's hardened atomic file replacement — as the
single write path behind kaya's publication build, replacing the hand-rolled
`write_atomic` in `src/publication/io.rs`.

## Why

kaya's `write_atomic` (src/publication/io.rs:38-56) stages every page through
a **fixed sibling path**: `<target>.tmp`. Three weaknesses, each verified
against the code:

1. **Concurrent-build collision.** Two kaya builds writing the same page in
   the same tree use the same `.tmp` staging path. The second `fs::write`
   truncates the file the first build is about to rename; a reader can
   observe a truncated or half-written page exactly when two builds race.
2. **No no-follow staging.** A symlink swapped in at `<target>.tmp`
   redirects the staged write; ddL's SEC-05 hardening (open no-follow) is the
   fleet's answer and kaya lacks it.
3. **No Windows robustness.** `std::fs::rename` on Windows can fail with a
   sharing violation while another process holds the target; genesis::fs
   rides those out with a bounded retry.

`genesis::fs` (genesis 0.15, already a dependency since kaya-haz) is the
fleet's port of the strongest implementation
(`dulce-de-leche/src/dot_ddl/persist.rs`): uniquely named sibling staging
file, no-follow open, atomic rename, bounded sharing retry, and typed JSON
helpers. No new runtime dependency.

## What Changes

- `src/publication/io.rs::write_atomic` delegates to `genesis::fs` for
  staging + rename; the `PublicationError::io` error shape is preserved, so
  no envelope or spec scenario changes.
- The fixed-`.tmp` staging path disappears; staging names become unique per
  write.

## Blast Radius

None on the wire or on spec scenarios: pages land byte-identical, the
existing publication specs (kaya-publications) keep passing unmodified.
Failure modes stay labeled `publication.io`.

## Out of Scope

- The ledger's append-only write path (open + `write_all`) — a different
  write discipline, already correct for its purpose.
- doctest report writes (`commands/doctest.rs:94`) — they write a report
  file once per run into a run-scoped directory; no concurrency to harden.
- Windows CI coverage — the retry logic is genesis-tested; kaya verifies by
  delegation.

## Sequencing

Fully independent of the rest of the batch (delta on the existing
`kaya-publications` capability; no shared files with the other changes).

