//! Integration tests for `kaya review`: document text analysis and ranking.
//!
//! The command reads a markdown/text document, strips markdown scaffolding
//! (code fences, inline code, links), and reports deterministic readability
//! metrics with an overall rank, following the ARI formula mapped from the
//! hemingwayapp.com reverse engineering (journal 2026-12-26).
//!
//! Statement-level `///` annotation comments satisfy sad's channel rule;
//! they attach to no item, so the unused-doc-comments lint is off here.
#![allow(unused_doc_comments)]

mod common;

use common::{assert_success_envelope, kaya, parse_envelope};
use serde_json::{Value, json};
use std::fs;

/// One short plain sentence per fixture: prose-only counts are easy to verify
/// by hand.
///
/// Counts: 13 words, 3 sentences, 61 letters.
#[test]
fn review_ranks_a_clear_document() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    let doc = dir.path().join("doc.md");
    fs::write(
        &doc,
        "Hola mundo. Esto es una prueba simple. Son diez palabras justas aqui dentro.",
    )?;

    let output = kaya(&dir).arg("review").arg("doc.md").output()?;
    assert!(
        output.status.success(),
        "review failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    let envelope = parse_envelope(&output);
    assert_success_envelope(&envelope);
    assert_eq!(envelope["envelope_kind"], json!("review"));

    let data = &envelope["data"];
    assert_eq!(data["document"], json!("doc.md"));
    assert_eq!(data["words"], json!(13));
    assert_eq!(data["sentences"], json!(3));
    assert_eq!(data["letters"], json!(61));
    /// ceil(13 / 250 * 60) = ceil(3.12) = 4
    assert_eq!(data["reading_time_seconds"], json!(4));
    /// ARI = 4.71*(61/13) + 0.5*(13/3) - 21.43 = 2.84 -> 3
    assert_eq!(data["grade"], json!(3));
    assert_eq!(data["rank"], json!("clear"));
    /// Stopword hits ("es", "una", "son") resolve `es` under default `auto`
    /// detection.
    assert_eq!(data["language"], json!("es"));
    /// Every sentence is < 14 words, so none is ever flagged.
    assert_eq!(data["hard_sentences"], json!(0));
    assert_eq!(data["very_hard_sentences"], json!(0));

    Ok(())
}

#[test]
fn review_flags_hard_and_very_hard_sentences() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    let doc = dir.path().join("doc.md");

    /// Short sentence: never flagged regardless of letter density.
    let short = ["extraordinario"; 10].join(" ") + ".";
    /// 15 words x 5 letters: per-sentence ARI = 4.71*5 + 0.5*15 - 21.43 = 9.62 -> 10 (hard).
    let hard = vec!["texto"; 15].join(" ") + ".";
    /// 20 words x 14 letters: per-sentence ARI = 4.71*14 + 0.5*20 - 21.43 = 54.51 -> 55 (very hard).
    let very_hard = vec!["extraordinario"; 20].join(" ") + ".";
    let text = format!("Hola mundo. {short} {hard} {very_hard}");
    fs::write(&doc, text)?;

    let output = kaya(&dir).arg("review").arg("doc.md").output()?;
    assert!(
        output.status.success(),
        "review failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    let envelope = parse_envelope(&output);
    assert_success_envelope(&envelope);

    let data = &envelope["data"];
    assert_eq!(data["words"], json!(47)); // 2 + 10 + 15 + 20
    assert_eq!(data["sentences"], json!(4));
    /// Letters: 9 + 140 + 75 + 280.
    assert_eq!(data["letters"], json!(504));
    /// Document ARI = 4.71*(504/47) + 0.5*(47/4) - 21.43 = 34.95 -> 35 -> very-hard band.
    assert_eq!(data["grade"], json!(35));
    assert_eq!(data["rank"], json!("very-hard"));
    /// The 10-word letter-heavy sentence stays unflagged; exactly one of each tier.
    assert_eq!(data["hard_sentences"], json!(1));
    assert_eq!(data["very_hard_sentences"], json!(1));
    /// No stopword hits in either set, so the documented tie default resolves
    /// English.
    assert_eq!(data["language"], json!("en"));

    Ok(())
}

#[test]
fn explicit_language_overrides_detection() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    let doc = dir.path().join("doc.md");
    fs::write(
        &doc,
        "Hola mundo. Esto es una prueba simple. Son diez palabras justas aqui dentro.",
    )?;

    /// Explicit `--language en` wins; detection is not consulted even though
    /// the stopword evidence points at Spanish.
    let output = kaya(&dir)
        .arg("review")
        .arg("doc.md")
        .arg("--language")
        .arg("en")
        .output()?;
    assert!(
        output.status.success(),
        "review failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    let envelope = parse_envelope(&output);
    assert_success_envelope(&envelope);
    let data = &envelope["data"];
    assert_eq!(data["language"], json!("en"));
    /// Metrics are unchanged by the language selection.
    assert_eq!(data["words"], json!(13));
    assert_eq!(data["grade"], json!(3));
    assert_eq!(data["rank"], json!("clear"));

    /// English-heavy document forced through `--language es`: the explicit
    /// selection is echoed back verbatim.
    fs::write(
        &doc,
        "The cat is black and the dog is loyal. This house is big and it is new.",
    )?;
    let output = kaya(&dir)
        .arg("review")
        .arg("doc.md")
        .arg("--language")
        .arg("es")
        .output()?;
    assert!(
        output.status.success(),
        "review failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    let envelope = parse_envelope(&output);
    assert_success_envelope(&envelope);
    assert_eq!(envelope["data"]["language"], json!("es"));

    Ok(())
}

#[test]
fn envelope_mirrors_report_fields() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    let doc = dir.path().join("doc.md");
    fs::write(
        &doc,
        "Hola mundo. Esto es una prueba simple. Son diez palabras justas aqui dentro.",
    )?;

    let output = kaya(&dir).arg("review").arg("doc.md").output()?;
    assert!(
        output.status.success(),
        "review failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    let envelope = parse_envelope(&output);
    assert_success_envelope(&envelope);
    assert_eq!(envelope["envelope_kind"], json!("review"));

    /// The envelope's data object mirrors exactly the report's fields: the
    /// language field completes the mirror, with nothing extra and nothing
    /// missing.
    let expected: std::collections::BTreeSet<String> = [
        "document",
        "letters",
        "words",
        "sentences",
        "reading_time_seconds",
        "grade",
        "rank",
        "hard_sentences",
        "very_hard_sentences",
        "language",
    ]
    .into_iter()
    .map(String::from)
    .collect();
    let actual: std::collections::BTreeSet<String> = envelope["data"]
        .as_object()
        .expect("review data is an object")
        .keys()
        .cloned()
        .collect();
    assert_eq!(actual, expected);
    assert_eq!(envelope["data"]["document"], json!("doc.md"));

    Ok(())
}

#[test]
fn review_ignores_markdown_code_and_links() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    let doc = dir.path().join("doc.md");
    fs::write(
        &doc,
        concat!(
            "Mira esto. [Guia](https://example.com/muy/largo/camino) util.\n",
            "Usa `este_comando_largo` hoy.\n",
            "```\n",
            "codigo sin terminador que si contara explotaria las metricas\n",
            "```\n",
        ),
    )?;

    let output = kaya(&dir).arg("review").arg("doc.md").output()?;
    assert!(output.status.success());

    let envelope = parse_envelope(&output);
    assert_success_envelope(&envelope);

    let data = &envelope["data"];
    /// Prose only: "Mira esto." + "Guia util." + "Usa hoy." — the link URL,
    /// the inline code span and the fenced block contribute nothing.
    assert_eq!(data["words"], json!(6));
    assert_eq!(data["sentences"], json!(3));
    assert_eq!(data["letters"], json!(22));
    /// ARI = 4.71*(22/6) + 0.5*(6/3) - 21.43 < 0 -> clamped to grade 0.
    assert_eq!(data["grade"], json!(0));
    assert_eq!(data["rank"], json!("clear"));
    assert_eq!(data["reading_time_seconds"], json!(2)); // ceil(6/250*60)
    assert_eq!(data["language"], json!("en"));

    Ok(())
}

#[test]
fn review_without_file_is_a_labeled_error() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;

    let output = kaya(&dir).arg("review").arg("nope.md").output()?;
    assert_eq!(output.status.code(), Some(1));

    let envelope: Value = parse_envelope(&output);
    assert_eq!(envelope["ok"], json!(false));
    assert_eq!(envelope["envelope_kind"], json!("error"));
    assert_eq!(envelope["data"], Value::Null);
    assert_eq!(
        envelope["error"]["label"],
        json!("missing-document"),
        "an absent document is the missing-document failure class"
    );

    let message = envelope["error"]["message"]
        .as_str()
        .ok_or("error envelopes carry a message")?;
    assert!(
        message.contains("nope.md"),
        "error message must name the document: {message}"
    );

    Ok(())
}
