---
tags: [pipeline-run:tdd-ro5-2026-12-29-comando-review-analizar-el-texto-de-un-documento-y-rankearlo-estilo-hemingway-ari, pipeline-step:red]
---

RED: command=cargo test --test review; expected failure=4/4 tests fallan porque 'kaya review' no existe — clap responde error label='usage' (unknown subcommand) y los casos de exito reciben status fallido. No es rotura de setup: el binario compila y el resto de suites pasan.
