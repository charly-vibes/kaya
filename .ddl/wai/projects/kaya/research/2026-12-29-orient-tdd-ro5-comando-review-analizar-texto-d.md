---
tags: [pipeline-run:tdd-ro5-2026-12-29-comando-review-analizar-el-texto-de-un-documento-y-rankearlo-estilo-hemingway-ari, pipeline-step:orient]
---

ORIENT: tdd-ro5 — Comando review (analizar texto de documento y rankearlo, estilo Hemingway/ARI). Contexto: investigación previa de hemingwayapp.com (omp session 01a2a265, journal 2026-12-26): análisis 100% client-side, formula ARI grade = max(round(4.71·letters/words + 0.5·words/sentences − 21.43), 0), umbrales hard/veryHard por perfil (NORMAL: min 14 palabras, hard≥10, veryHard≥14; oración < min nunca se marca). kaya: Rust CLI MVP-1, comandos en src/commands/ + clap enum en src/main.rs, tests en tests/. bd: 0 open issues (hay que crear ticket). openspec: changes existentes completos; este trabajo será un change nuevo add-review-command. Sin patrones previos de review/rank en wai.
