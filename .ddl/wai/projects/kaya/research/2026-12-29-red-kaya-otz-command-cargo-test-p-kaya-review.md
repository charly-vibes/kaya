---
tags: [pipeline-run:tdd-ro5u-2026-12-29-kaya-otz-hierarchy-core, pipeline-step:red]
---

RED kaya-otz: command='cargo test -p kaya-review' result: compiles; 6/6 hierarchy tests fail (todo!()/empty paragraphs); shipped analysis (6) + language (5) suites green. TWO SPEC CORRECTIONS made during red (spec is authority, test followed): (1) driver scenario arithmetic — the fixture sentence is 6 words/68 letters, raw = 4.71*(68/6)+0.5*6-21.43 = 34.95, grade 35 (my authored 4 words/44 letters/29.42 was wrong); spec + test corrected together. (2) paragraph field-name collision — spec listed count and vec both as 'sentences'; resolved: count 'sentences', vec 'sentence_reports'; spec corrected. Also pinned for GREEN: document grade uses the whole-prose split (level-local formula) while the document 'sentences' FIELD is the rollup sum — they differ only for unterminated paragraphs; shipped fixtures are all single-paragraph so the pass-to-pass suite is unaffected.
