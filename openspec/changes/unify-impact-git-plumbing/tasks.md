# Tasks: unify-impact-git-plumbing

## 1. Red

- [x] 1.1 Test: `kaya impact --staged` outside a git repository → failure
      envelope with the pre-change `kaya.impact.*` label and exit code
      (pin the mapping before touching the reads)

## 2. Green

- [x] 2.1 Swap `git_changed_paths`'s two branches to
      `genesis::git::staged_files` / `changed_files_between`; map
      `GitError` onto the existing `Failure` labels
- [x] 2.2 Confirm the adapter and `git_ledger_event_ids` are untouched
      (grep audit)

## 3. Verify

- [x] 3.1 kaya-impact scenarios pass unmodified; full `cargo test` green
- [x] 3.2 `ah check --run-tests`, `openspec validate --strict`, clippy clean
