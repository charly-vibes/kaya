---
tags: [pipeline-run:tdd-ro5u-2026-12-29-kaya-5q5-review-bindings-and-docs, pipeline-step:plan]
---

GREEN kaya-5q5: 18 runner tomls under .espectacular/changes/add-review-command/kaya-review/ (canonical slugs from ah's own check output; tool_version 0.12.3; descriptions document indirect mappings); two new runner-target tests; crate contract tests moved to root tests/kaya_review_{language,analysis,portability}.rs — root package is the espectacular cargo runner's scope (config [runners] cargo = [cargo, test]; every prior capability keeps contract tests in the root package; crate zero-dep manifest + its pin travel with the portability test); README commands table gains kaya review + wasm-portable paragraph; CHANGELOG Unreleased Added section; tasks 4.1-4.3 ticked. Verified: ah check --changes add-review-command --run-tests -> kaya-review findings 0; cargo test -p kaya-review 0 tests (moved); root kaya_review_* 12/12; just lint green; just test 43 suites ok.
