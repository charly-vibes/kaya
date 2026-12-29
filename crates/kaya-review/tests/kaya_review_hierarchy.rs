//! Integration tests for the `kaya-review` paragraph hierarchy
//! (kaya-otz RED).
//!
//! These pin the paragraph splitting and pure rollups, the level-local
//! grades, the per-sentence detail fields, the formula drivers, and the
//! unchanged shipped metrics against exact fixture documents.
//!
//! Statement-level `///` annotation comments satisfy sad's channel rule;
//! they attach to no item, so the unused-doc-comments lint is off here.
#![allow(unused_doc_comments)]

use kaya_review::{DominantDriver, FlagStatus, Language, Rank, drivers, review, sentence_report};

/// A two-paragraph document: document counts are exact sums of the
/// paragraph counts, and paragraph counts sum their sentences.
#[test]
fn counts_roll_up_exactly() {
    /// Three sentences in the first paragraph, one longer sentence in
    /// the second: the composite document is reviewed in English.
    let document = "Para one has three sentences. Here is the second. \
                    And the third one ends it.\n\n\
                    Para two is a single longer sentence with many words to grade on its own now.";
    let report = review(document, Language::English);

    /// Exactly two paragraphs, in document order, with 0-based
    /// sequential indices.
    assert_eq!(report.paragraphs.len(), 2);
    assert_eq!(report.paragraphs[0].index, 0);
    assert_eq!(report.paragraphs[1].index, 1);

    /// Document letters, words, and sentences equal the paragraph sums.
    let letters: u64 = report.paragraphs.iter().map(|p| p.letters).sum();
    let words: u64 = report.paragraphs.iter().map(|p| p.words).sum();
    let sentences: u64 = report.paragraphs.iter().map(|p| p.sentences).sum();
    assert_eq!(report.letters, letters);
    assert_eq!(report.words, words);
    assert_eq!(report.sentences, sentences);

    /// Paragraph letters, words, and sentence counts equal the sums over
    /// their own sentence reports.
    for paragraph in &report.paragraphs {
        assert_eq!(
            paragraph.sentences as usize,
            paragraph.sentence_reports.len()
        );
        let letters: u64 = paragraph.sentence_reports.iter().map(|s| s.letters).sum();
        let words: u64 = paragraph.sentence_reports.iter().map(|s| s.words).sum();
        assert_eq!(paragraph.letters, letters);
        assert_eq!(paragraph.words, words);
    }

    /// Document hard/very-hard counts equal the paragraph tier sums.
    let hard: u64 = report.paragraphs.iter().map(|p| p.hard_sentences).sum();
    let very_hard: u64 = report
        .paragraphs
        .iter()
        .map(|p| p.very_hard_sentences)
        .sum();
    assert_eq!(report.hard_sentences, hard);
    assert_eq!(report.very_hard_sentences, very_hard);
}

/// Grades are level-local: a single long sentence grades harder at its
/// paragraph level than nine short ones, and the document grade is the
/// whole-prose formula — neither paragraph's.
#[test]
fn paragraph_grades_are_level_local() {
    /// Paragraph A: one 30-word 5-letter sentence —
    /// round(4.71*5 + 0.5*30 - 21.43) = round(17.12) = 17.
    let para_a = format!("{}.", ["texto"; 30].join(" "));

    /// Paragraph B: nine "texto dos tres." sentences — 12 letters each
    /// (5+3+4), so the paragraph grades round(4.71*4 + 1.5 - 21.43) =
    /// round(-1.09) clamped to 0 at its own level.
    let para_b = (0..9)
        .map(|_| "texto dos tres.".to_string())
        .collect::<Vec<_>>()
        .join(" ");

    /// Whole-prose formula: 258 letters (150 + 108), 57 words, 10
    /// sentences — 4.71*(258/57) + 0.5*5.7 - 21.43 = 2.74 -> grade 3,
    /// which is neither A's 17 nor B's 0.
    let document = format!("{para_a}\n\n{para_b}");
    let report = review(&document, Language::English);

    assert_eq!(report.paragraphs.len(), 2);
    assert_eq!(report.paragraphs[0].grade, 17);
    assert_eq!(report.paragraphs[1].grade, 0);
    assert!(report.paragraphs[0].grade > report.paragraphs[1].grade);
    assert_ne!(report.grade, report.paragraphs[0].grade);
    assert_ne!(report.grade, report.paragraphs[1].grade);
}

/// A collapsed fenced code block between two prose paragraphs ends the
/// first paragraph: the fence collapses to one empty line.
#[test]
fn collapsed_fence_ends_paragraph() {
    /// The fence between "antes" and "despues." collapses to a single
    /// blank line, ending the first paragraph.
    let document = "antes\n\n```\ncodigo\n```\n\ndespues.";
    let report = review(document, Language::English);

    assert_eq!(report.paragraphs.len(), 2);
    assert_eq!(report.paragraphs[0].index, 0);
    assert_eq!(report.paragraphs[1].index, 1);
}

/// Every paragraph report carries exactly the spec's fields, coherent
/// and 0-based sequentially indexed.
#[test]
fn paragraph_report_carries_fields() {
    /// Two one-sentence paragraphs: fields are asserted by name and
    /// value coherence.
    let report = review(
        "Primera linea aqui.\n\nSegunda linea alli.",
        Language::Spanish,
    );
    assert_eq!(report.paragraphs.len(), 2);
    for (i, paragraph) in report.paragraphs.iter().enumerate() {
        assert_eq!(paragraph.index, i as u64);
        assert_eq!(paragraph.sentences, 1);
        assert_eq!(paragraph.sentence_reports.len(), 1);
        assert!(paragraph.words > 0);
        assert!(paragraph.letters > 0);
        assert_eq!(paragraph.hard_sentences, 0);
        assert_eq!(paragraph.very_hard_sentences, 0);
        assert_eq!(paragraph.rank, Rank::Clear);
        assert_eq!(paragraph.sentence_reports[0].flagged, FlagStatus::None);
    }
}

/// The hierarchy leaves the nine shipped metrics exactly as shipped for
/// the thirteen-word Spanish fixture, with one paragraph.
#[test]
fn shipped_metrics_unchanged() {
    /// The shipped thirteen-word Spanish document, unchanged.
    let report = review(
        "Hola mundo. Esto es una prueba simple. Son diez palabras justas aqui dentro.",
        Language::from_code("es").unwrap(),
    );
    assert_eq!(report.words, 13);
    assert_eq!(report.sentences, 3);
    assert_eq!(report.letters, 61);
    assert_eq!(report.reading_time_seconds, 4);
    assert_eq!(report.grade, 3);
    assert_eq!(report.rank, Rank::Clear);
    assert_eq!(report.hard_sentences, 0);
    assert_eq!(report.very_hard_sentences, 0);
    assert_eq!(report.language, Language::Spanish);
    assert_eq!(report.paragraphs.len(), 1);
}

/// Drivers report the formula's own inputs; negative raw clamps with
/// `clamped: true`; a zero-word sentence reports raw 0 with
/// `letters_per_word` dominant.
#[test]
fn drivers_report_inputs_and_clamp() {
    /// Six words, 68 letters (The 3, extraordinarily 15, complicated 11,
    /// infrastructure 14, unfortunately 13, deteriorated 12): lpw = 68/6,
    /// raw = 4.71*(68/6) + 0.5*6 - 21.43 = 34.95, grade 35, letters-per-word
    /// dominant (53.4 vs 3.0).
    let long = sentence_report(
        0,
        "The extraordinarily complicated infrastructure \
                                  unfortunately deteriorated.",
    );
    assert!((long.raw - 34.95).abs() < 1e-9, "raw was {}", long.raw);
    assert_eq!(long.grade, 35);
    assert_eq!(long.rank, Rank::VeryHard);
    assert_eq!(long.drivers.dominant, DominantDriver::LettersPerWord);
    assert_eq!(long.drivers.words_per_sentence, 6.0);
    assert!((long.drivers.letters_per_word - 68.0 / 6.0).abs() < 1e-9);
    assert!(!long.clamped);

    /// A short two-word sentence scores negative raw: clamped true, the
    /// negative raw survives, and the grade clamps to 0.
    let short = sentence_report(0, "I am.");
    assert!(short.raw < 0.0);
    assert!(short.clamped);
    assert_eq!(short.grade, 0);
    assert_eq!(short.flagged, FlagStatus::None);

    /// A zero-word (whitespace-only) fragment reports raw 0 with
    /// letters_per_word dominant.
    let empty = sentence_report(0, "   ");
    assert_eq!(empty.raw, 0.0);
    assert!(!empty.clamped);
    assert_eq!(empty.grade, 0);
    assert_eq!(empty.drivers.dominant, DominantDriver::LettersPerWord);

    /// The `drivers` helper itself mirrors the dominance rule on plain
    /// inputs: letters dominate at lpw 11 / wps 4 (51.81 >= 2).
    let d = drivers(44.0, 4.0);
    assert_eq!(d.dominant, DominantDriver::LettersPerWord);

    /// Words-per-sentence dominates when the letter term is lighter:
    /// 4.71*0.15 = 0.71 < 0.5*20 = 10.
    let d = drivers(3.0, 20.0);
    assert_eq!(d.dominant, DominantDriver::WordsPerSentence);
}

/// The scoped rollup ruling: a fragment spanning an unterminated
/// paragraph keeps the document's shipped whole-prose count while the
/// paragraph values show the split (three blocks, two whole-prose
/// fragments — the middle block never terminates).
#[test]
fn unterminated_paragraphs_keep_shipped_count() {
    /// Whole-prose split: "Para um tem fim." + the spanning fragment
    /// "Fragmento sem ponto continua\n\nnoutra linha." = 2 sentences;
    /// the three paragraph blocks hold one fragment each = 3.
    let document = "Para um tem fim.\n\nFragmento sem ponto continua\n\nnoutra linha.";
    let report = review(document, Language::English);
    assert_eq!(report.sentences, 2);
    assert_eq!(report.paragraphs.len(), 3);
    let paragraph_fragments: u64 = report.paragraphs.iter().map(|p| p.sentences).sum();
    assert_eq!(paragraph_fragments, 3);
    /// Letters and words are splitting-independent: they still sum.
    let paragraph_letters: u64 = report.paragraphs.iter().map(|p| p.letters).sum();
    let paragraph_words: u64 = report.paragraphs.iter().map(|p| p.words).sum();
    assert_eq!(paragraph_letters, report.letters);
    assert_eq!(paragraph_words, report.words);
}

/// Flagged tiers roll up through the paragraph level: a paragraph whose
/// 20-word 13-letter sentence grades 50 (very-hard) carries the tier,
/// and the document tier count equals the paragraph sum.
#[test]
fn tier_counts_roll_up_through_paragraphs() {
    /// The long sentence: 20 words x 13 letters — lpw 13, wps 20,
    /// raw = 4.71*13 + 0.5*20 - 21.43 = 49.8 -> grade 50, words >= 14
    /// so the guard lifts and grade >= 14 flags very-hard.
    let long = format!("{}.", ["extraordinary"; 20].join(" "));
    let document = format!("Pone contexto breve aqui.\n\n{long}");
    let report = review(&document, Language::English);
    assert_eq!(report.paragraphs[0].hard_sentences, 0);
    assert_eq!(report.paragraphs[0].very_hard_sentences, 0);
    assert_eq!(report.paragraphs[1].very_hard_sentences, 1);
    assert_eq!(report.paragraphs[1].hard_sentences, 0);
    assert_eq!(report.very_hard_sentences, 1);
    assert_eq!(report.hard_sentences, 0);
}
