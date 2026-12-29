---
tags: [pipeline-run:tdd-ro5u-2026-12-29-kaya-bpa-envelope-v2, pipeline-step:green]
---

DESIGN kaya-bpa (green realization): envelope_data keeps the nine shipped keys byte-identical and appends paragraphs (nine fields + sentence_reports), findings (check as_str + coordinates + word), suggestions (kind-tagged: split-sentence {after_word,from,to_left,to_right} | simplify-word {word,letters}), divergence ({document_grade,paragraph_indices,paragraph_grades} | null). Wire-name matchers for flagged (none|hard|very_hard) and dominant (letters_per_word|words_per_sentence) live in the wrapper as small fns since the frozen crate lacks as_str for those enums; rank reuses the crate's as_str.
