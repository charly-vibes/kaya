---
tags: [pipeline-run:tdd-ro5u-2026-11-27-unify-impact-git-plumbing-impact-change-sets-via-genesis-git, pipeline-step:orient]
---

ORIENT unify-impact-git-plumbing: git_changed_paths (impact.rs:232-241) shells 'diff --cached --name-only -z' / 'diff --name-only -z base..HEAD'; genesis::git::staged_files(root) and changed_files_between(root,base,head) are the same queries (changes.rs:61-84) with GitError{NotInRepo, Git{args,code,stderr},...}. Failure labels today: kaya.impact.git_io (spawn fail + non-zero). Acceptance: staged change-set equals pre-change behavior; git failure keeps kaya.impact.* label + exit; adapter + git_ledger_event_ids untouched. Genesis uses its own runner (root param) — need root: cwd.
