# Project status brief

## Purpose / current state

none

## Focus

none

## In flight

- kaya-bm6 — Release v0.5.0 never published: build-darwin cancelled twice (macos-13 pool starvation), publish skipped (status: open; priority: 1; age: 0d)
- kaya-e5r — ddl doctor: resolve all fail/warn findings (beads relocation, agents sync, env divergences, README front door) (status: open; priority: 1; age: 1d)
- kaya-0ek — bindings + PR (add-style-checks) (status: open; priority: 2; age: 1d; blocked by: kaya-7g3, kaya-vfh, kaya-xz4)
- kaya-4dx — evaluate: render specodelic graph views (states/precedence/wiring) in kaya docs (status: open; priority: 2; age: 1d)
- kaya-7g3 — serial-comma opt-in (Strunk r2) (status: open; priority: 2; age: 1d; blocked by: kaya-vfh)
- kaya-7gr — wai: native .ddl/wai state lookup (upstream of DDL-5e98.3.6) (status: open; priority: 2; age: 1d)
- kaya-ac3 — Comando review: analizar el texto de un documento y rankearlo (ARI, estilo Hemingway) (status: open; priority: 2; age: 1d)
- kaya-bnb — espectacular: kaya-event/kaya-model runners match zero tests (18 no-tests-ran) (status: open; priority: 2; age: 1d)
- kaya-bpo — ddl: init/sync re-render drops the appended SESSION-PROTOCOL span (status: open; priority: 2; age: 1d)
- kaya-vfh — flags collection + higiene de puntuacion (4 checks) (status: open; priority: 2; age: 1d)
- kaya-xz4 — misuse-lookup con datos en por perfil (Strunk V x hidden-actions) (status: open; priority: 2; age: 1d; blocked by: kaya-vfh)
- kaya-zeo — native .ddl/kaya/ state lookup (ddl DDL-5e98.3.8) (status: open; priority: 2; age: 1d)
- kaya-745 — turu sync tears nested managed wrappers out of AGENTS.md (status: open; priority: 3; age: 1d)
- kaya-spr — specodelic: beads probe hardcodes .beads/config.yaml (status: open; priority: 3; age: 1d)

## Blocked / waiting

- kaya-0ek — bindings + PR (add-style-checks) (status: open; priority: 2; age: 1d; blocked by: kaya-7g3, kaya-vfh, kaya-xz4)
- kaya-7g3 — serial-comma opt-in (Strunk r2) (status: open; priority: 2; age: 1d; blocked by: kaya-vfh)
- kaya-xz4 — misuse-lookup con datos en por perfil (Strunk V x hidden-actions) (status: open; priority: 2; age: 1d; blocked by: kaya-vfh)

## Next / ready

- kaya-bm6 — Release v0.5.0 never published: build-darwin cancelled twice (macos-13 pool starvation), publish skipped (status: open; priority: 1; age: 0d)
- kaya-e5r — ddl doctor: resolve all fail/warn findings (beads relocation, agents sync, env divergences, README front door) (status: open; priority: 1; age: 1d)
- kaya-4dx — evaluate: render specodelic graph views (states/precedence/wiring) in kaya docs (status: open; priority: 2; age: 1d)
- kaya-7gr — wai: native .ddl/wai state lookup (upstream of DDL-5e98.3.6) (status: open; priority: 2; age: 1d)
- kaya-ac3 — Comando review: analizar el texto de un documento y rankearlo (ARI, estilo Hemingway) (status: open; priority: 2; age: 1d)
(6 more omitted)

## Parked

none

### Needs re-triage

none

## Recent

- 0cf98f21f3b19ee20a47868ad108bfd3d89ecbce chore: session close artifacts (handoff, pending-resume, whisper release notes) (2026-12-30T12:39:47Z)
- fd42ab1da69aa6773598047d0d65fea6f8bd2236 release: version-require the kaya-review dependency for crates.io publishing (kaya-grk) (2026-12-30T12:26:19Z)
- ef8961649a9e5752b3e6ca3910a39644025c0f00 chore(record): capture scheduled snapshot (2026-12-30T11:55:54Z)
- 08128ec02e54264eba32da2369bb2186e5a4b59e ci: build darwin on the macos-13 x64 pool (kaya-grk) (2026-12-30T01:10:09Z)
- cee9faf979958f24a8b41abb43db1cdfe3e47745 ci: publish kaya-review before kaya-vibes on release (kaya-grk) (2026-12-30T00:35:25Z)
(195 more omitted)

## Health + confidence

Health: **amber** — basis: signals — owner: none — reason: orphan_commits: 9 commits in the 14-day window link no tracker id or open work-item path: 015febe4363f1034f12a3027088feaf52a54eabf (beads: tickets de implementacion para add-review-command y add-style-checks); 0cf98f21f3b19ee20a47868ad108bfd3d89ecbce (chore: session close artifacts (handoff, pending-resume, whisper release notes)); 28f8cfd123801a75a3fe190c9e030b6bfa5248f4 (openspec: propose add-style-checks (revision de libros de estilo)); 2f2d5672a5d549a986c59bb19b4ac8ff9d62c83d (openspec: add-review-command endurece reglas (spec review)); 82b10935643a6cff179abc55abc60abf3a9c8c44 (chore(record): capture scheduled snapshot); 8d3604e42b9cf7b0f4715982f9a9570d767f672d (beads: fixes del issue-review (tracer-bullet rule of 5)); 9847295f599471ea89dd09bd49c6f72bc537b1c7 (chore(record): capture scheduled snapshot); c3226cec4c459fa256ef4ac39357943886559bd3 (openspec: add-review-command gana independencia, wasm y lenguajes); ef8961649a9e5752b3e6ca3910a39644025c0f00 (chore(record): capture scheduled snapshot); spec_change_without_bead: openspec changes link no tracker id: `add-style-checks` changed 1 days ago
- signal: orphan commits — 9 commits in the 14-day window link no tracker id or open work-item path: 015febe4363f1034f12a3027088feaf52a54eabf (beads: tickets de implementacion para add-review-command y add-style-checks); 0cf98f21f3b19ee20a47868ad108bfd3d89ecbce (chore: session close artifacts (handoff, pending-resume, whisper release notes)); 28f8cfd123801a75a3fe190c9e030b6bfa5248f4 (openspec: propose add-style-checks (revision de libros de estilo)); 2f2d5672a5d549a986c59bb19b4ac8ff9d62c83d (openspec: add-review-command endurece reglas (spec review)); 82b10935643a6cff179abc55abc60abf3a9c8c44 (chore(record): capture scheduled snapshot); 8d3604e42b9cf7b0f4715982f9a9570d767f672d (beads: fixes del issue-review (tracer-bullet rule of 5)); 9847295f599471ea89dd09bd49c6f72bc537b1c7 (chore(record): capture scheduled snapshot); c3226cec4c459fa256ef4ac39357943886559bd3 (openspec: add-review-command gana independencia, wasm y lenguajes); ef8961649a9e5752b3e6ca3910a39644025c0f00 (chore(record): capture scheduled snapshot)
- signal: spec change without bead — openspec changes link no tracker id: `add-style-checks` changed 1 days ago

## Sources & freshness

| source | status | observed_at | staleness | detail |
| --- | --- | --- | --- | --- |
| beads | present | 2026-12-30T17:56:40Z | fresh | none |
| git | present | 2026-12-30T12:39:47Z | fresh | none |
| openspec | present | 2026-12-29T23:33:19Z | fresh | none |
| whisper | present | 2026-12-29T18:20:58Z | fresh | none |
| curation | missing | none | unknown | .podras/curation.toml does not exist |

Curation: updated_at none; confirmed_at none.

Freshness: generated_at 2026-12-30T17:56:40Z; per-source observed_at and staleness are listed above.
