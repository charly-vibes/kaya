//! Mechanical-fix and divergence tests for kaya-d7b (RED phase).
//!
//! Purpose: pin the split-sentence and simplify-word suggestions and the
//! divergence note through the public `review(...)` surface only — every
//! test carries presence assertions against `report.suggestions` or
//! `report.divergence`, so all seven fail while the core still ships
//! empty suggestions and no divergence (RED) and pass once GREEN wires
//! `suggestions::suggestions` and `suggestions::divergence` into
//! `review`.
//!
//! Responsibilities: one spec scenario per test, snake_cased from the
//! ADDED requirements "Split candidate ordering", "Split selection and
//! measured effect", "Word-candidate suggestions", and
//! "Document-paragraph divergence note" in
//! `openspec/changes/add-review-hierarchy/specs/kaya-review/spec.md`.
//!
//! Rationale: the spec is authority; every expected grade and gap below
//! is hand-computed from the ARI formula
//! `4.71·(letters/words) + 0.5·(words/sentences) − 21.43` (sentences=1
//! for split halves) and pinned so GREEN cannot drift.

#![allow(unused_doc_comments)]

use kaya_review::{Language, Suggestion, review};

/// Hand-computed helper: the suggestion's wire kind and coordinates,
/// asserted only through `review(...)` output.
fn coords(s: &Suggestion) -> (u64, u64, &'static str) {
    match s {
        Suggestion::SplitSentence {
            paragraph_index,
            sentence_index,
            ..
        } => (*paragraph_index, *sentence_index, s.as_str()),
        Suggestion::SimplifyWord {
            paragraph_index,
            sentence_index,
            ..
        } => (*paragraph_index, *sentence_index, s.as_str()),
    }
}

/// The comma fixture: `potent robust candid vivid, potent robust candid
/// vivid.` — 8 words, 48 letters, one sentence: raw
/// 4.71·6 + 4 − 21.43 = 10.83 -> grade 11 (`hard`). The comma gap after
/// word 4 splits into two 24-letter/4-word halves: raw 8.83 -> grade 9
/// (`moderate`) each; max 9 < 11 -> the punctuation gap wins and the
/// suggestion carries from `hard`, to `moderate` and `moderate`.
#[test]
fn punctuation_gap_wins_when_best() {
    let report = review(
        "potent robust candid vivid, potent robust candid vivid.",
        Language::English,
    );
    let splits: Vec<_> = report
        .suggestions
        .iter()
        .filter(|s| s.as_str() == "split-sentence")
        .collect();
    assert_eq!(
        splits,
        [&Suggestion::SplitSentence {
            paragraph_index: 0,
            sentence_index: 0,
            after_word: 4,
            from: kaya_review::Rank::Hard,
            to_left: kaya_review::Rank::Moderate,
            to_right: kaya_review::Rank::Moderate,
        }]
    );
}

/// The no-improvement fixture: `fortune fortune fortune.` — 3 words, 21
/// letters, raw 13.04 -> grade 13 (`very-hard`). Gap 1 halves (12, 13),
/// gap 2 halves (13, 12): max 13 each — never strictly below 13, so no
/// split-sentence suggestion exists. (`fortune` itself still yields a
/// simplify-word candidate: the sentence is letters-per-word dominant.)
#[test]
fn no_improving_candidate_emits_nothing() {
    let report = review("fortune fortune fortune.", Language::English);
    assert!(
        !report
            .suggestions
            .iter()
            .any(|s| s.as_str() == "split-sentence"),
        "no candidate improves grade 13: {:?}",
        report.suggestions
    );
    assert_eq!(
        report.suggestions,
        [Suggestion::SimplifyWord {
            paragraph_index: 0,
            sentence_index: 0,
            word: "fortune".into(),
            letters: 7,
        }]
    );
}

/// The all-gaps fixture: `fortune fortune fortune fortune.` — 4 words,
/// 28 letters, raw 13.54 -> grade 14 (`very-hard`). No punctuation, no
/// conjunction, so every inter-word gap is a candidate: gaps 1 (12, 13),
/// 2 (13, 13), 3 (13, 12) — max 13 each, all < 14; the tie resolves to
/// the smallest gap 1, from `very-hard` to `hard` (12) and `very-hard`
/// (13).
#[test]
fn without_punctuation_or_conjunctions_every_gap_is_a_candidate() {
    let report = review("fortune fortune fortune fortune.", Language::English);
    assert_eq!(
        report
            .suggestions
            .iter()
            .filter(|s| s.as_str() == "split-sentence")
            .collect::<Vec<_>>(),
        [&Suggestion::SplitSentence {
            paragraph_index: 0,
            sentence_index: 0,
            after_word: 1,
            from: kaya_review::Rank::VeryHard,
            to_left: kaya_review::Rank::Hard,
            to_right: kaya_review::Rank::VeryHard,
        }]
    );
}

/// The conjunction fixture: `potent virile potent and robust strict
/// opaque candid potent.` — 9 words (8 six-letter words + `and`), 51
/// letters, raw 4.71·(51/9) + 4.5 − 21.43 = 9.76 -> grade 10 (`hard`).
/// No punctuation; the conjunction gap is 3 (before `and`): left 18
/// letters/3 words -> 8.33 -> grade 8 (`moderate`), right 33 letters/6
/// words (`and` rides in the right half) -> 7.48 -> grade 7
/// (`moderate` — the moderate band is 7-9); max 8 < 10. Only
/// conjunction gaps are candidates here — over ALL gaps, gap 2 would
/// win with max 8.
#[test]
fn conjunction_gaps_become_candidates() {
    let report = review(
        "potent virile potent and robust strict opaque candid potent.",
        Language::English,
    );
    assert_eq!(
        report
            .suggestions
            .iter()
            .filter(|s| s.as_str() == "split-sentence")
            .collect::<Vec<_>>(),
        [&Suggestion::SplitSentence {
            paragraph_index: 0,
            sentence_index: 0,
            after_word: 3,
            from: kaya_review::Rank::Hard,
            to_left: kaya_review::Rank::Moderate,
            to_right: kaya_review::Rank::Moderate,
        }]
    );
}

/// The long-word fixture: `The extraordinarily complicated
/// infrastructure unfortunately deteriorated.` — 6 words, 68 letters,
/// grade 35 (`very-hard`), letters-per-word dominant. Exactly five
/// simplify-word candidates, longest first then first occurrence:
/// extraordinarily (15 — the spec scenario's 16 was a miscount),
/// infrastructure (14), unfortunately (13),
/// deteriorated (12), complicated (11). No split suggestion exists —
/// no gap improves the grade (every split keeps a half at >= 35; e.g.
/// gap 3 gives (26, 41)).
#[test]
fn longest_words_named_as_candidates() {
    let report = review(
        "The extraordinarily complicated infrastructure unfortunately deteriorated.",
        Language::English,
    );
    let words: Vec<(&str, u64)> = report
        .suggestions
        .iter()
        .filter_map(|s| match s {
            Suggestion::SimplifyWord { word, letters, .. } => Some((word.as_str(), *letters)),
            _ => None,
        })
        .collect();
    assert_eq!(
        words,
        [
            ("extraordinarily", 15),
            ("infrastructure", 14),
            ("unfortunately", 13),
            ("deteriorated", 12),
            ("complicated", 11),
        ]
    );
    /// Equal lengths keep first occurrence (RO5U EDGE-002 pin): the
    /// punctuation fixture's four six-letter words stay in sentence
    /// order, not alphabetical or unstable order.
    let tie = review(
        "potent robust candid vivid, potent robust candid vivid.",
        Language::English,
    );
    let tie_words: Vec<&str> = tie
        .suggestions
        .iter()
        .filter_map(|s| match s {
            Suggestion::SimplifyWord { word, .. } => Some(word.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(tie_words, ["potent", "robust", "candid", "vivid"]);
    assert!(
        !report
            .suggestions
            .iter()
            .any(|s| s.as_str() == "split-sentence"),
        "no split improves grade 35: {:?}",
        report.suggestions
    );
}

/// The divergence fixture. Present case: `Hola mundo.\n\nfortune
/// fortune fortune.` — whole document 30 letters (Hola 4 + mundo 5 +
/// fortune 7x3), 5 words, 2 fragments: raw 4.71·6 + 1.25 − 21.43 = 8.08
/// -> grade 8 (<= 9), while paragraph 1 grades 13 (>= 10): divergence
/// is present with document_grade 8 and paragraph [1] at [13]. Absent
/// case: the shipped thirteen-word Spanish document grades 3 with a
/// single paragraph — both sides of the 9/10 boundary agree, so
/// divergence is absent.
#[test]
fn divergence_note_present_and_absent() {
    let mixed = review("Hola mundo.\n\nfortune fortune fortune.", Language::Spanish);
    assert_eq!(
        mixed.divergence,
        Some(kaya_review::DivergenceNote {
            document_grade: 8,
            paragraph_indices: vec![1],
            paragraph_grades: vec![13],
        })
    );
    let concordant = review(
        "Hola mundo. Esto es una prueba simple. Son diez palabras justas aqui dentro.",
        Language::Spanish,
    );
    assert_eq!(concordant.divergence, None);
}

/// The ordering fixture: `potent robust candid vivid, potent robust
/// candid vivid.` followed by a blank line and `The extraordinarily
/// complicated infrastructure unfortunately deteriorated.` Paragraph 0
/// yields four simplify-words (potent, robust, candid, vivid) plus its
/// split-sentence; paragraph 1 yields five simplify-words. All of
/// paragraph 0's suggestions precede paragraph 1's; within one sentence
/// the wire kind is non-decreasing ("simplify-word" < "split-sentence"),
/// so the split-sentence is the last of paragraph 0's five.
#[test]
fn suggestions_ordered_by_paragraph_sentence_kind() {
    let report = review(
        "potent robust candid vivid, potent robust candid vivid.\n\nThe extraordinarily \
         complicated infrastructure unfortunately deteriorated.",
        Language::English,
    );
    assert_eq!(report.suggestions.len(), 10, "{:?}", report.suggestions);
    let expected: Vec<(u64, u64)> = vec![(0, 0); 5].into_iter().chain(vec![(1, 0); 5]).collect();
    let actual: Vec<(u64, u64)> = report
        .suggestions
        .iter()
        .map(|s| {
            let (p, s, _) = coords(s);
            (p, s)
        })
        .collect();
    assert_eq!(actual, expected, "{:?}", report.suggestions);
    let paragraph_0 = &report.suggestions[..5];
    assert!(
        matches!(paragraph_0[4], Suggestion::SplitSentence { .. }),
        "split-sentence is the last of paragraph 0: {:?}",
        paragraph_0
    );
    for start in [0, 5] {
        let group = &report.suggestions[start..start + 5];
        let kinds: Vec<&str> = group.iter().map(|s| s.as_str()).collect();
        assert!(
            kinds.windows(2).all(|w| w[0] <= w[1]),
            "kinds non-decreasing within the sentence group: {:?}",
            kinds
        );
    }
}

/// The drafted reverse direction (document 10+, every paragraph 9-) is
/// arithmetically unreachable: the document raw score is a weighted
/// average of paragraph raw scores, so a hard document and its
/// hard paragraphs land on the same side and divergence stays absent
/// (RO5U EDGE-001 resolved by spec amendment — the direction was
/// dropped, not pinned). A hard single-paragraph document: grade 14,
/// paragraph grade 14, no note.
#[test]
fn divergence_absent_when_document_is_hard_with_its_paragraph() {
    let report = review("fortune fortune fortune fortune.", Language::English);
    assert_eq!(report.grade, 14);
    assert_eq!(report.paragraphs[0].grade, 14);
    assert_eq!(report.divergence, None);
    /// Two hard paragraphs under a hard document: same side, no note.
    let two = review(
        "fortune fortune fortune fortune.\n\nfortune fortune fortune fortune.",
        Language::English,
    );
    assert_eq!(two.grade, 14);
    assert_eq!(two.divergence, None);
}

/// The split-selection minimum is over the candidate's MAXIMUM half
/// grade (RO5U CORR-001 falsifier): two comma gaps compete — gap 3
/// gives (8, 14), gap 9 gives (13, 10); gap 9 wins on max 13 < 14 even
/// though its left grade (13) exceeds the incumbent's left (8).
#[test]
fn split_selection_minimizes_the_maximum_half_grade() {
    let report = review(
        "potent robust candid, potent potent robust candid abcdefgh \
         abcdefgh, abcdefg abcdef abcdef.",
        Language::English,
    );
    let splits: Vec<&Suggestion> = report
        .suggestions
        .iter()
        .filter(|s| s.as_str() == "split-sentence")
        .collect();
    assert_eq!(
        splits,
        [&Suggestion::SplitSentence {
            paragraph_index: 0,
            sentence_index: 0,
            after_word: 9,
            from: kaya_review::Rank::VeryHard,
            to_left: kaya_review::Rank::VeryHard,
            to_right: kaya_review::Rank::Hard,
        }]
    );
}
