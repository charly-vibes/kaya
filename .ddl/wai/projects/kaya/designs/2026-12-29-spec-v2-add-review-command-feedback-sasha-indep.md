---
tags: [pipeline-run:tdd-ro5-2026-12-29-comando-review-analizar-el-texto-de-un-documento-y-rankearlo-estilo-hemingway-ari, pipeline-step:green]
---

SPEC v2 add-review-command (feedback sasha): independencia + wasm + bilingüe. Core pasa a crate propio kaya-review (workspace, cero deps, funciones puras review(&str, Language) -> ReviewReport), compilable a wasm32-unknown-unknown (gate just wasm-check en CI); CLI = wrapper fino. Métrica agnóstica: is_alphanumeric ya cuenta acentos, ¡¿ son aperturas; perfiles en/es con stopwords para detección (score, empate->en, --language override); agregar lenguaje = variante + perfil + tests; refusal unsupported-language. Sin serde en el crate hasta necesidad real; glue wasm-bindgen/JS queda como delta futuro. spec.md 6 req/10 escenarios, layer 9 constraints/12 propiedades. Commit 220a7a5.
