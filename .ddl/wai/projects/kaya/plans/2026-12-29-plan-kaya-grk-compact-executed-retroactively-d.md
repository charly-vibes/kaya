---
tags: [pipeline-run:tdd-ro5u-2026-12-29-kaya-grk-bindings-docs-ship, pipeline-step:plan]
---

PLAN kaya-grk (compact, executed retroactively): desired behavior = task 5.1 runners for every add-review-hierarchy scenario + 5.2 README/CHANGELOG + ship tail. Out of scope: code (frozen — shipped otz/6wz/d7b/bpa), push/PR/archive (HITL, since completed under authorization). Tests = ah check --changes add-review-hierarchy --run-tests green (240 passed, findings 0) + just lint/test/wasm-check. Files: .espectacular/changes/add-review-hierarchy/kaya-review/*.toml (23), the-envelope-mirrors-the-report-fields.toml description, .espectacular/config.toml (--workspace), README.md, CHANGELOG.md. Commit: grk commit d9cd5600fb + beads close fef6872766.
