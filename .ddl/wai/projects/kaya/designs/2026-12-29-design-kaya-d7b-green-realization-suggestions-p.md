---
tags: [pipeline-run:tdd-ro5u-2026-12-29-kaya-d7b-fixes-divergence, pipeline-step:green]
---

DESIGN kaya-d7b (green realization): suggestions(paragraph_reports, paragraph_texts) walks sentence_reports (grade >= 10 class, guard-independent), tokenizes from paragraph_texts via split_sentences (indices agree by construction); split_candidate_gaps three-tier priority (punctuation suffix class, conjunction next-token class after trim+lowercase, else all gaps) returning ascending gaps so the strict < keeps smallest-gap ties; halves graded ari(trimmed letters, words, 1); emit only on strict improvement; SimplifyWord distinct-by-lowercase-trimmed-key, letters >= 5 alphanumeric count, stable longest-first/first-occurrence; final stable sort by (paragraph, sentence, as_str). divergence(document_grade, paragraph_reports): doc <= 9 offenders grade >= 10; doc >= 10 offenders all-paragraphs <= 9; else None.
