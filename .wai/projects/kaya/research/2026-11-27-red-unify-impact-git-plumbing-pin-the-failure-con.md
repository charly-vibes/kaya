---
tags: [pipeline-run:tdd-ro5u-2026-11-27-unify-impact-git-plumbing-impact-change-sets-via-genesis-git, pipeline-step:plan]
---

RED unify-impact-git-plumbing: pin the failure contract before the swap — test in tests/impact.rs: run impact --staged in a non-git tempdir, assert exit code and label kaya.impact.git_io (today's behavior: git exits 128). Expected: RED test green pre-change (it pins), then stays green post-swap; the real red is the label-preservation test failing if genesis mapping broke it.
