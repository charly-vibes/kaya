---
tags: [pipeline-run:tdd-ro5u-2026-11-27-unify-impact-git-plumbing-impact-change-sets-via-genesis-git, pipeline-step:plan]
---

PLAN unify-impact-git-plumbing: (1) RED: pin today's failure contract in tests/impact.rs — impact --staged in a non-git tempdir keeps exit code and label kaya.impact.git_io. (2) GREEN: git_changed_paths → genesis::git::staged_files / changed_files_between(cwd); GitError mapped onto failure('kaya.impact.git_io', ...). (3) Audit adapter + git_ledger_event_ids untouched; full cargo test; impact scenarios unmodified.
