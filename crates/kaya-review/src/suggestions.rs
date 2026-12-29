//! Mechanical fix suggestions and the divergence note (kaya-d7b).
//!
//! Purpose: turn the hierarchy's per-sentence detail into the report's
//! `suggestions` list (split-sentence, simplify-word) and the optional
//! `divergence` note, from the paragraph reports plus their texts —
//! advisory mechanical fixes, never rewrites or synonyms.
//!
//! Responsibilities: `suggestions` (split candidates, selection, and
//! word candidates) and `divergence` (document-vs-paragraph band
//! disagreement).
//!
//! Rationale: a suggestion must carry its measured effect (from/to
//! ranks) so the researcher sees what mechanical change moves the
//! number; the divergence note reports the disagreement as a fact
//! rather than hiding it behind the document average.

use crate::analysis::{rank, split_sentences};
use crate::findings::{DivergenceNote, Suggestion};
use crate::hierarchy::{DominantDriver, ParagraphReport, SentenceReport};

/// The mechanical fix suggestions for a whole report, ordered by
/// paragraph index, then sentence index, then kind (`as_str`:
/// "simplify-word" < "split-sentence").
///
/// GREEN contract (spec: Split candidate ordering / Split selection and
/// measured effect / Word-candidate suggestions):
///
/// - Split candidates exist only for sentences grading 10 or higher at
///   sentences=1 (`sentence_reports` with `grade >= 10`). Candidate
///   gaps, in priority order: gaps immediately after a token ending in
///   `,` `;` `:` `—`; then gaps immediately before a conjunction from
///   `and, but, or, so, yet, for, nor`; if neither kind exists, every
///   inter-word gap.
/// - Each candidate gap g splits into left tokens 1..=g and right
///   tokens g+1..=n, each half graded at sentences=1
///   (`4.71·(letters/words) + 0.5·words − 21.43`, clamped at 0). The
///   chosen gap minimizes `max(left grade, right grade)`; ties resolve
///   to the smallest gap. A `split-sentence` suggestion is emitted only
///   when that maximum is strictly below the sentence's grade, carrying
///   `after_word` (1-based), the `from` rank and left/right `to` ranks;
///   otherwise no split suggestion.
/// - When a suggestion-class sentence (grade >= 10, independent of the
///   14-word tier guard) has `letters_per_word` as its dominant driver,
///   one `simplify-word` suggestion per distinct word of 5 or more
///   letters, ordered longest first then first occurrence, carrying the
///   word and its letter count.
///
/// `paragraph_texts` is the paragraph texts parallel to
/// `paragraph_reports` (tokenization source for candidate words/gaps).
fn split_candidate_gaps(tokens: &[&str]) -> Vec<usize> {
    let n = tokens.len();
    let punctuation: Vec<usize> = (1..n)
        .filter(|&g| {
            matches!(
                tokens[g - 1].chars().last(),
                Some(',') | Some(';') | Some(':') | Some('—')
            )
        })
        .collect();
    if !punctuation.is_empty() {
        return punctuation;
    }
    let conjunctions: Vec<usize> = (1..n)
        .filter(|&g| {
            let next = tokens[g]
                .trim_matches(|c: char| !c.is_alphanumeric())
                .to_lowercase();
            matches!(
                next.as_str(),
                "and" | "but" | "or" | "so" | "yet" | "for" | "nor"
            )
        })
        .collect();
    if !conjunctions.is_empty() {
        return conjunctions;
    }
    (1..n).collect()
}

fn half_grade(tokens: &[&str], from: usize, to: usize) -> u64 {
    let mut letters = 0u64;
    let mut words = 0u64;
    for token in &tokens[from..to] {
        words += 1;
        letters += token.chars().filter(|c: &char| c.is_alphanumeric()).count() as u64;
    }
    crate::analysis::ari(letters as f64, words as f64, 1.0)
}

pub fn suggestions(
    paragraph_reports: &[ParagraphReport],
    paragraph_texts: &[String],
) -> Vec<Suggestion> {
    let mut out = Vec::new();
    for (p, par) in paragraph_reports.iter().enumerate() {
        let sentences = split_sentences(&paragraph_texts[p]);
        for (s, sr) in par.sentence_reports.iter().enumerate() {
            if sr.grade < 10 {
                continue;
            }
            let tokens: Vec<&str> = sentences[s].split_whitespace().collect();
            out.extend(split_suggestion(p as u64, s as u64, sr, &tokens));
            out.extend(simplify_suggestions(p as u64, s as u64, sr, &tokens));
        }
    }
    // A stable sort keeps the generators' order (longest-first words,
    // ascending gaps) within one (paragraph, sentence, kind).
    out.sort_by(|a, b| {
        let key = |s: &Suggestion| match s {
            Suggestion::SplitSentence {
                paragraph_index,
                sentence_index,
                ..
            }
            | Suggestion::SimplifyWord {
                paragraph_index,
                sentence_index,
                ..
            } => (*paragraph_index, *sentence_index),
        };
        let (ap, as_) = key(a);
        let (bp, bs) = key(b);
        (ap, as_, a.as_str()).cmp(&(bp, bs, b.as_str()))
    });
    out
}

/// The best split-sentence suggestion for one suggestion-class sentence,
/// or None when no candidate improves on it.
///
/// Candidate gaps arrive from `split_candidate_gaps` in ascending order,
/// so the strict `<` on the candidate's maximum half grade keeps the
/// smallest gap on ties; the suggestion is emitted only when that maximum
/// is strictly below the sentence's own grade, carrying the measured
/// from/to ranks.
fn split_suggestion(
    paragraph_index: u64,
    sentence_index: u64,
    sr: &SentenceReport,
    tokens: &[&str],
) -> Option<Suggestion> {
    let n = tokens.len();
    if n < 2 {
        return None;
    }
    let mut best: Option<(usize, u64, u64)> = None;
    for g in split_candidate_gaps(tokens) {
        let left = half_grade(tokens, 0, g);
        let right = half_grade(tokens, g, n);
        let worst = left.max(right);
        if best.is_none_or(|(_, bl, br)| worst < bl.max(br)) {
            best = Some((g, left, right));
        }
    }
    let (g, left, right) = best?;
    (left.max(right) < sr.grade).then(|| Suggestion::SplitSentence {
        paragraph_index,
        sentence_index,
        after_word: g as u64,
        from: rank(sr.grade),
        to_left: rank(left),
        to_right: rank(right),
    })
}

/// The simplify-word suggestions for one suggestion-class sentence whose
/// dominant driver is `letters_per_word`: one per distinct word of 5 or
/// more alphanumeric letters (the shipped letter semantics — accents and
/// digits count, matching `review`'s counter), ordered longest first then
/// first occurrence.
fn simplify_suggestions(
    paragraph_index: u64,
    sentence_index: u64,
    sr: &SentenceReport,
    tokens: &[&str],
) -> Vec<Suggestion> {
    if sr.drivers.dominant != DominantDriver::LettersPerWord {
        return Vec::new();
    }
    let mut candidates: Vec<(String, String, u64)> = Vec::new();
    for token in tokens {
        let trimmed = token.trim_matches(|c: char| !c.is_alphanumeric());
        let letters = trimmed
            .chars()
            .filter(|c: &char| c.is_alphanumeric())
            .count() as u64;
        if letters < 5 {
            continue;
        }
        let key = trimmed.to_lowercase();
        if candidates.iter().any(|(k, _, _)| *k == key) {
            continue;
        }
        candidates.push((key, trimmed.to_string(), letters));
    }
    candidates.sort_by_key(|a| std::cmp::Reverse(a.2));
    candidates
        .into_iter()
        .map(|(_, word, letters)| Suggestion::SimplifyWord {
            paragraph_index,
            sentence_index,
            word,
            letters,
        })
        .collect()
}

/// The document-vs-paragraph divergence note, when the bands disagree.
///
/// GREEN contract (spec: Document-paragraph divergence note): the
/// document grade is the report's own whole-prose grade (the shipped
/// formula over the stripped prose), never a mix of paragraph grades.
/// The note is present when the document grade is 9 or lower and some
/// paragraph grades 10 or higher (the drafted reverse direction is
/// arithmetically unreachable: the document raw score is a weighted
/// average of paragraph raw scores and cannot round below its hardest
/// paragraph), carrying `document_grade` and the offending paragraphs'
/// indices and grades (ascending index order). Otherwise `None`.
pub fn divergence(
    document_grade: u64,
    paragraph_reports: &[ParagraphReport],
) -> Option<DivergenceNote> {
    let offending: Vec<usize> = if document_grade <= 9 {
        paragraph_reports
            .iter()
            .enumerate()
            .filter(|(_, p)| p.grade >= 10)
            .map(|(i, _)| i)
            .collect()
    } else {
        Vec::new()
    };
    if offending.is_empty() {
        return None;
    }
    Some(DivergenceNote {
        document_grade,
        paragraph_indices: offending.iter().map(|&i| i as u64).collect(),
        paragraph_grades: offending
            .iter()
            .map(|&i| paragraph_reports[i].grade)
            .collect(),
    })
}
