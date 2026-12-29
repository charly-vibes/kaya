//! Document text review: readability metrics and an overall rank.
//!
//! Responsibilities: read a markdown/text document, strip markdown
//! scaffolding (fenced code blocks, inline code spans, link/image targets),
//! count letters, words and sentences, score the Automated Readability Index
//! for the document and per sentence, and rank the document in coarse bands.
//!
//! Rationale: the formula and thresholds follow the hemingwayapp.com client
//! engine (journal 2026-12-26): letters are alphanumeric characters,
//! sentences split on `. ! ? …`, per-sentence flags require at least 14
//! words (the NORMAL profile — shorter sentences are never flagged), hard is
//! grade >= 10 and very hard grade >= 14, and reading time assumes 250 words
//! per minute. The command is standalone: it touches no ledger.

use std::fs;
use std::path::Path;

use kaya::envelope::Envelope;
use serde_json::json;

use crate::Failure;
use crate::failure;

pub(crate) fn cmd_review(document: &Path) -> Result<Envelope, Failure> {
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
    Ok(Envelope::ok(
        "review",
        report(&text, &document.display().to_string()),
    ))
}

/// Score the prose and shape the `review` envelope's data object.
fn report(text: &str, name: &str) -> serde_json::Value {
    let prose = strip_markdown(text);
    let letters = prose.chars().filter(|c| c.is_alphanumeric()).count();
    let words = prose.split_whitespace().count();
    let sentences = split_sentences(&prose);

    let grade = ari(letters as f64, words as f64, sentences.len() as f64);
    let (hard, very_hard) = flagged_sentences(&sentences);

    json!({
        "document": name,
        "words": words,
        "sentences": sentences.len(),
        "letters": letters,
        "reading_time_seconds": ((words as f64) / 250.0 * 60.0).ceil() as u64,
        "grade": grade,
        "rank": rank(grade),
        "hard_sentences": hard,
        "very_hard_sentences": very_hard,
    })
}

/// The Automated Readability Index, clamped at grade 0.
///
/// `grade = round(4.71·letters/words + 0.5·words/sentences − 21.43)`; an
/// empty or letterless document scores 0 rather than dividing by zero.
fn ari(letters: f64, words: f64, sentences: f64) -> u64 {
    if words == 0.0 || sentences == 0.0 {
        return 0;
    }
    let raw = 4.71 * (letters / words) + 0.5 * (words / sentences) - 21.43;
    raw.round().max(0.0) as u64
}

/// Map a document grade onto its coarse rank band.
fn rank(grade: u64) -> &'static str {
    match grade {
        0..=6 => "clear",
        7..=9 => "moderate",
        10..=12 => "hard",
        _ => "very-hard",
    }
}

/// Count sentences whose per-sentence grade lands in each flagged tier.
///
/// Sentences shorter than 14 words are never flagged, mirroring the NORMAL
/// profile's minimum-sentence guard.
fn flagged_sentences(sentences: &[String]) -> (u64, u64) {
    let mut hard = 0;
    let mut very_hard = 0;
    for sentence in sentences {
        let words = sentence.split_whitespace().count();
        if words < 14 {
            continue;
        }
        let letters = sentence.chars().filter(|c| c.is_alphanumeric()).count();
        let grade = ari(letters as f64, words as f64, 1.0);
        if grade >= 14 {
            very_hard += 1;
        } else if grade >= 10 {
            hard += 1;
        }
    }
    (hard, very_hard)
}

/// Split prose into sentence texts on the `. ! ? …` terminators.
///
/// A trailing fragment without a terminator still counts as one sentence.
fn split_sentences(prose: &str) -> Vec<String> {
    let mut sentences = Vec::new();
    let mut current = String::new();
    for ch in prose.chars() {
        if matches!(ch, '.' | '!' | '?' | '…') {
            let trimmed = current.trim();
            if !trimmed.is_empty() {
                sentences.push(trimmed.to_string());
            }
            current.clear();
        } else {
            current.push(ch);
        }
    }
    let trimmed = current.trim();
    if !trimmed.is_empty() {
        sentences.push(trimmed.to_string());
    }
    sentences
}

/// Remove the markdown scaffolding prose metrics must ignore.
///
/// Fenced code blocks drop wholesale, inline code spans (backtick pairs)
/// drop their content, and link/image targets `](url)` drop their URL while
/// the bracketed text survives.
fn strip_markdown(text: &str) -> String {
    let mut fenced = String::with_capacity(text.len());
    let mut in_fence = false;
    for line in text.lines() {
        if line.trim_start().starts_with("```") {
            in_fence = !in_fence;
            continue;
        }
        if !in_fence {
            fenced.push_str(line);
            fenced.push('\n');
        }
    }
    strip_link_targets(&strip_inline_code(&fenced))
}

/// Drop the content of backtick-delimited inline code spans.
fn strip_inline_code(text: &str) -> String {
    text.split('`')
        .enumerate()
        .filter(|(index, _)| index % 2 == 0)
        .map(|(_, segment)| segment)
        .collect()
}

/// Remove `](url)` link/image targets, keeping the bracketed text.
fn strip_link_targets(text: &str) -> String {
    let mut stripped = text.to_string();
    while let Some(open) = stripped.find("](") {
        let Some(close) = stripped[open..].find(')').map(|offset| open + offset) else {
            break;
        };
        stripped.replace_range(open..=close, "");
    }
    stripped
        .chars()
        .filter(|c| *c != '[' && *c != ']')
        .collect()
}
