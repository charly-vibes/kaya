---
tags: [pipeline-run:tdd-ro5-2026-12-29-comando-review-analizar-el-texto-de-un-documento-y-rankearlo-estilo-hemingway-ari, pipeline-step:plan]
---

PLAN: comando 'kaya review <path>' — analiza el texto de un documento y lo rankea (estilo Hemingway/ARI, de la investigación de hemingwayapp.com).

DESEADO:  → envelope JSON (envelope_kind='review') con métricas deterministas: letters/words/sentences (\w letters; sentences por . ! ? …), reading_time_seconds = words/250·60, grade ARI del documento = max(round(4.71·L/W + 0.5·W/S − 21.43), 0), rank por banda (grade≤6 'clear', 7–9 'moderate', 10–12 'hard', ≥13 'very-hard'), y conteo de oraciones hard/very-hard: ARI por oración (sentences=1) con umbral NORMAL (hard≥10, veryHard≥14), oraciones <14 palabras nunca se marcan. Markdown: se strippean code fences, inline code y links antes de contar.

FUERA DE ALCANCE: los 9 checks léxicos de Hemingway (adverbios, pasiva, qualifiers...), perfiles ACCESSIBLE/TECHNICAL, interacción con el ledger (review es standalone, no requiere .kaya/), fixes/sugerencias.

TESTS (tests/review.rs, TDD red primero):
1. review_ranks_a_clear_document — texto simple corto → success envelope, grade bajo, rank='clear', reading_time correcto.
2. review_flags_hard_and_very_hard_sentences — oración larga compleja → hard_count/very_hard_count > 0; oración corta nunca marcada.
3. review_ignores_markdown_code_and_links — fences/inline code/links no skewean las métricas.
4. review_without_file_is_a_labeled_error — path inexistente → error etiquetado (patrón status_without_ledger_is_a_labeled_error).

NARROW: cargo test --test review
FULL: just lint && just test (y just ci antes de PR)

FILES: src/main.rs (variante Review en Commands), src/commands/review.rs (nuevo), src/commands/mod.rs, tests/review.rs (nuevo), README.md (lista de comandos), CHANGELOG.md. Ticket bd: crear kaya-* para este trabajo.
