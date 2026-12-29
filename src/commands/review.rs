//! `kaya review` command: a thin wrapper over the kaya-review core.
//!
//! Responsibilities: the command body only — read the document file, resolve
//! the requested language, call the core `review` engine, and map the
//! resulting report onto the genesis-style envelope. Every counting,
//! scoring and segmentation helper lives in the kaya-review crate.
//!
//! Rationale: the wrapper owns file IO, language resolution, and the
//! envelope mapping; the analysis logic stays in the library where it is
//! unit-tested in isolation.

use crate::Failure;
use crate::failure;
use kaya::envelope::Envelope;
use kaya_review::{
    CheckFinding, DominantDriver, FlagStatus, Language, ParagraphReport, ReviewReport,
    SentenceReport, Suggestion, review, strip_markdown,
};
use serde_json::json;
use std::fs;
use std::path::Path;

use crate::ReviewLanguage;

pub(crate) fn cmd_review(document: &Path, language: ReviewLanguage) -> Result<Envelope, Failure> {
    let text = fs::read_to_string(document).map_err(|err| match err.kind() {
        std::io::ErrorKind::NotFound => failure(
            "missing-document",
            format!("document {} does not exist", document.display()),
        ),
        _ => failure(
            "document-io",
            format!("failed to read {}: {err}", document.display()),
        ),
    })?;
    let resolved = match language {
        ReviewLanguage::Auto => Language::detect(&strip_markdown(&text)),
        ReviewLanguage::En => Language::English,
        ReviewLanguage::Es => Language::Spanish,
    };
    let report = review(&text, resolved);
    Ok(Envelope::ok(
        "review",
        envelope_data(&report, &document.display().to_string()),
    ))
}

/// The envelope data: exactly the nine shipped `ReviewReport` field names,
/// the document path, and the four hierarchy fields — nothing else.
fn envelope_data(report: &ReviewReport, document: &str) -> serde_json::Value {
    json!({
        "document": document,
        "letters": report.letters,
        "words": report.words,
        "sentences": report.sentences,
        "reading_time_seconds": report.reading_time_seconds,
        "grade": report.grade,
        "rank": report.rank.as_str(),
        "hard_sentences": report.hard_sentences,
        "very_hard_sentences": report.very_hard_sentences,
        "language": report.language.code(),
        "paragraphs": report
            .paragraphs
            .iter()
            .map(paragraph_data)
            .collect::<Vec<_>>(),
        "findings": report
            .findings
            .iter()
            .map(finding_data)
            .collect::<Vec<_>>(),
        "suggestions": report
            .suggestions
            .iter()
            .map(suggestion_data)
            .collect::<Vec<_>>(),
        "divergence": report
            .divergence
            .as_ref()
            .map(|note| {
                json!({
                    "document_grade": note.document_grade,
                    "paragraph_indices": note.paragraph_indices,
                    "paragraph_grades": note.paragraph_grades,
                })
            }),
    })
}

fn paragraph_data(paragraph: &ParagraphReport) -> serde_json::Value {
    json!({
        "index": paragraph.index,
        "letters": paragraph.letters,
        "words": paragraph.words,
        "sentences": paragraph.sentences,
        "grade": paragraph.grade,
        "rank": paragraph.rank.as_str(),
        "hard_sentences": paragraph.hard_sentences,
        "very_hard_sentences": paragraph.very_hard_sentences,
        "sentence_reports": paragraph
            .sentence_reports
            .iter()
            .map(sentence_data)
            .collect::<Vec<_>>(),
    })
}

fn sentence_data(sentence: &SentenceReport) -> serde_json::Value {
    json!({
        "index": sentence.index,
        "words": sentence.words,
        "letters": sentence.letters,
        "grade": sentence.grade,
        "rank": sentence.rank.as_str(),
        "flagged": flag_status_str(sentence.flagged),
        "raw": sentence.raw,
        "clamped": sentence.clamped,
        "drivers": {
            "letters_per_word": sentence.drivers.letters_per_word,
            "words_per_sentence": sentence.drivers.words_per_sentence,
            "dominant": dominant_driver_str(sentence.drivers.dominant),
        },
        "findings": sentence.findings,
    })
}

fn finding_data(finding: &CheckFinding) -> serde_json::Value {
    json!({
        "check": finding.check.as_str(),
        "paragraph_index": finding.paragraph_index,
        "sentence_index": finding.sentence_index,
        "word_index": finding.word_index,
        "word": finding.word,
    })
}

fn suggestion_data(suggestion: &Suggestion) -> serde_json::Value {
    match suggestion {
        Suggestion::SplitSentence {
            paragraph_index,
            sentence_index,
            after_word,
            from,
            to_left,
            to_right,
        } => json!({
            "kind": "split-sentence",
            "paragraph_index": paragraph_index,
            "sentence_index": sentence_index,
            "after_word": after_word,
            "from": from.as_str(),
            "to_left": to_left.as_str(),
            "to_right": to_right.as_str(),
        }),
        Suggestion::SimplifyWord {
            paragraph_index,
            sentence_index,
            word,
            letters,
        } => json!({
            "kind": "simplify-word",
            "paragraph_index": paragraph_index,
            "sentence_index": sentence_index,
            "word": word,
            "letters": letters,
        }),
    }
}

fn flag_status_str(flagged: FlagStatus) -> &'static str {
    match flagged {
        FlagStatus::None => "none",
        FlagStatus::Hard => "hard",
        FlagStatus::VeryHard => "very_hard",
    }
}

fn dominant_driver_str(dominant: DominantDriver) -> &'static str {
    match dominant {
        DominantDriver::LettersPerWord => "letters_per_word",
        DominantDriver::WordsPerSentence => "words_per_sentence",
    }
}
