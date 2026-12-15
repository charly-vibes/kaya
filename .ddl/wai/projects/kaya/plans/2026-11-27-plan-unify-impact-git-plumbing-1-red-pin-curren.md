---
tags: [pipeline-run:tdd-ro5u-2026-11-27-unify-impact-git-plumbing-impact-change-sets-via-genesis-git, pipeline-step:orient]
---

PLAN unify-impact-git-plumbing: (1) RED pin current failure contract: test kaya impact --staged outside a git repo → exit code + kaya.impact.git_io label (capture BEFORE swap). (2) GREEN: git_changed_paths(staged,base) → genesis::git::{staged_files, changed_files_between}(cwd); map GitError::Git/NotInRepo → failure('kaya.impact.git_io', ...) preserving label; keep BTreeSet return. (3) grep audit adapter untouched; full cargo test; existing impact scenarios unmodified.
