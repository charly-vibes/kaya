---
tags: [pipeline-run:tdd-ro5u-2026-12-29-kaya-otz-hierarchy-core, pipeline-step:green]
---

DESIGN kaya-otz (green realization): paragraphs(prose) -> Vec<ParagraphReport> — line-scan splitter (blank-after-trim ends block, consecutive collapse, EOF closes trailing block, empty-fragment blocks skipped), per-paragraph re-split via shipped split_sentences, level-local ari/rank per paragraph; sentence_report(index, sentence) — whitespace words, alphanumeric letters, shipped ari guard+round, 14-word tier guard for FlagStatus, raw/clamped exposed, drivers dominance 4.71*lpw >= 0.5*wps with zero-word -> LettersPerWord; review() rolls document sentences/tier counts from paragraph sums while grade keeps the whole-prose denominator (pinned contract for unterminated paragraphs); findings/suggestions stay empty placeholder structs (kaya-6wz/d7b). Wire-up fixes: crate::hierarchy path, paragraphs: paragraph_reports field binding.
