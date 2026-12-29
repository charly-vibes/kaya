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
use kaya_review::{Language, ReviewReport, review, strip_markdown};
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

/// The envelope data: exactly the nine `ReviewReport` field names plus the
/// document path — nothing else.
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
    })
}
