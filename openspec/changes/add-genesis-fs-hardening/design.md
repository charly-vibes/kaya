# Design: add-genesis-fs-hardening

## Context

`src/publication/io.rs::write_atomic` is the single write path for built
pages (`publication/build.rs::write_pages` calls it per page). Its staging
name is deterministic: `path + ".tmp"`. genesis 0.15 (already a dependency
from kaya-haz) ships `genesis::fs` — the fleet-hardened port of ddL's
`persist.rs`, proposed fleet-wide in genesis's `add-fs-module` change.

## Goals / Non-Goals

- Goal: one hardened write path for publication pages; delete the local
  re-implementation.
- Non-goal: adopting `genesis::fs`'s typed JSON helpers — kaya's pages are
  written as pre-rendered text, not via a JSON staging API.
- Non-goal: changing the ledger append path or doctest reports.

## Decisions

**Delegate, do not re-wrap.** `write_atomic` keeps its
`Result<(), PublicationError>` signature and renders `genesis::fs` errors
through the existing `PublicationError::io` mapping, so callers
(`build.rs`, `plan.rs`) do not change. The genesis call sits where the two
manual `fs::` calls sit today.

**Why not keep the local version and just fix the `.tmp` name?** The
no-follow staging and Windows sharing retry are the parts kaya cannot
re-derive cheaply; both are genesis-tested, and the fleet plan
(add-fs-module) exists precisely so tools stop re-inventing them. One
delegation point is cheaper than three diverging atomic-write
implementations across the suite.

## Risks / Trade-offs

- genesis::fs's error text may differ from the current rename error message;
  the label (`publication.io`) and the file-naming shape are preserved, and
  no spec scenario asserts the exact message.
- Staging names become non-deterministic; nothing in the spec or tests
  asserts the staging name (only the "one visible step" property).

## Migration Plan

1. Swap `write_atomic`'s body to the genesis call behind the existing error
   mapping (red-first: the concurrent-staging scenario needs a test that
   drives two writes through `write_atomic` and asserts both targets stay
   complete).
2. Run the kaya-publications scenarios + full `cargo test`; `ah check`.
3. Delete the now-dead local staging code.
