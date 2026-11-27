# Proposal: unify-impact-git-plumbing

Route `kaya impact`'s change-set reads through `genesis::git` where its API
matches, ending the hand-rolled porcelain parsing in
`src/commands/impact.rs`. Scope is deliberately partial: only the two reads
genesis already owns.

## Why

`commands/impact.rs` re-implements two git reads genesis 0.15 ships:

- `git_changed_paths` (src/commands/impact.rs:232-243) shells
  `git diff --cached --name-only -z` / `git diff --name-only -z base..HEAD`
  and splits on NUL — `genesis::git::staged_files` and
  `genesis::git::changed_files_between` are the same reads, plus env-policy
  scrubbing the fleet standardized (genesis's add-git-interface change).
- The adapter (`src/adapters/git.rs`) separately parses
  `git log --format=%H%x1f%aI%x1f%s` — a bespoke, spec'd format with its own
  error taxonomy and unborn-HEAD semantics.

The duplication is small but diverging: kaya's copies carry no env policy,
so two tools can answer "what changed" differently under the same
environment.

## What Changes

- `git_changed_paths` delegates to `genesis::git::staged_files` /
  `changed_files_between`; `Failure` labels and findings are preserved
  (genesis's `GitError` maps onto the existing `kaya.impact.*` labels).
- The git adapter and `git_ledger_event_ids` (which needs the raw patch —
  genesis does not expose it) stay hand-rolled.

## Blast Radius

Behavior-preserving for clean repositories: the reads are the same porcelain
queries. The env-policy scrubbing is the only intentional delta and only
differs where the environment itself was non-deterministic.

## Out of Scope

- The git adapter's `git log` format and error taxonomy (spec'd by
  kaya-adapters; genesis::git has no equivalent for it).
- `git_ledger_event_ids`'s patch read (no genesis API).
- Any new subcommand or flag.

## Explicitly Deferred

If the fleet later wants one git seam across tools (genesis's
add-git-interface direction), the adapter and the patch read are the
remaining kaya-side work — tracked here as the boundary, not silently out.

## Sequencing

Fully independent of the rest of the batch (delta on the existing
`kaya-impact` capability; no shared files with the other changes).
