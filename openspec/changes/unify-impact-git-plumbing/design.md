# Design: unify-impact-git-plumbing

## Context

genesis 0.15's `git::changes` exposes exactly the two queries
`git_changed_paths` re-implements (`staged_files`, `changed_files_between`),
plus an env-policy parameter kaya ignores today. The adapter's `git log`
format and `git_ledger_event_ids`'s patch read have no genesis counterpart
and are spec'd locally (kaya-adapters, kaya-impact).

## Goals / Non-Goals

- Goal: delete the duplicated porcelain parsing; gain the fleet env policy.
- Non-goal: unifying the adapter or the patch read (no API; spec'd
  locally; changing them risks kaya-adapters/kaya-impact contracts).
- Non-goal: changing any finding name or exit code.

## Decisions

**Delegation with a thin error map.** `git_changed_paths` keeps its
signature and `Failure` output; genesis's `GitError` maps to the existing
labels. One match arm, no new abstraction.

**Why not adopt `EnvPolicy` explicitly?** genesis's default policy is the
fleet behavior; kaya gets it by calling the no-policy variants (or the
default), matching what other adopters do. A kaya-specific policy would
defeat the comparability that motivates the change.

## Risks / Trade-offs

- genesis's porcelain parsing may treat edge cases slightly differently
  (quoted paths in `-z` output are not quoted, so risk is low); the
  equality scenario in the spec is the guard — existing kaya-impact
  scenarios must pass unmodified.
- genesis may shell out differently (its `runner.rs`); behavior-visible
  only through error text, which the label mapping normalizes.

## Migration Plan

1. Red: the label/exit preservation test for a git failure outside a repo.
2. Green: swap the two reads; map `GitError`.
3. Verify: kaya-impact scenarios unmodified, full `cargo test`,
   `ah check --run-tests`, strict validate.
