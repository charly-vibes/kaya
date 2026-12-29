---
tags: [pipeline-run:tdd-ro5u-2026-12-29-kaya-c09-wasm-portability-gate, pipeline-step:plan]
---

PLAN kaya-c09: desired behavior = spec scenario The core compiles for wasm32-unknown-unknown (cargo check -p kaya-review --target wasm32-unknown-unknown succeeds with no feature toggles or cfg stubs) wired into CI via the wasm-check just recipe. Out of scope: no test surface changes (zero-dep pure design is the guarantee), no recipe for other crates. Narrow verification: just wasm-check exits 0. Full: just ci green (now including wasm-check). Files: justfile only. Commit: work commit then beads close with sha. Red-equivalent note: this ticket adds a gate, not behavior — no failing-test phase applies; the proof is the recipe's clean run.
