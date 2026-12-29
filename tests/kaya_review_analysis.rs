//! Integration tests for the `kaya-review` analysis core (kaya-ju5 RED).
//!
//! These pin the nine-field review report, the readability grade and
//! band, markdown stripping, sentence splitting, and the per-sentence
//! difficulty tiers against exact fixture documents.
//!
//! Statement-level `///` annotation comments satisfy sad's channel rule;
//! they attach to no item, so the unused-doc-comments lint is off here.
#![allow(unused_doc_comments)]

use kaya_review::{
    Language, Rank, ari, flagged_sentences, review, split_sentences, strip_markdown,
};

/// A plain thirteen-word Spanish document lands at grade 3, band clear,
/// four seconds of reading time, and flags nothing.
#[test]
fn plain_thirteen_word_document() {
    /// Thirteen words across three sentences: the composite report is
    /// pinned field by field.
    let report = review(
        "Hola mundo. Esto es una prueba simple. Son diez palabras justas aqui dentro.",
        Language::from_code("es").unwrap(),
    );
    assert_eq!(report.words, 13);
    assert_eq!(report.sentences, 3);
    assert_eq!(report.letters, 61);
    assert_eq!(report.reading_time_seconds, 4); // ceil(13*60/250)
    assert_eq!(report.grade, 3); // 4.71*61/13 + 0.5*13/3 - 21.43 = 2.84 -> 3
    assert_eq!(report.rank, Rank::Clear);
    assert_eq!(report.hard_sentences, 0);
    assert_eq!(report.very_hard_sentences, 0);
    assert_eq!(report.language, Language::Spanish);
}

/// Letter density drives the tiers: a 10x14-letter sentence stays under
/// the guard, a 15x5 one grades hard, a 20x14 one grades very hard.
#[test]
fn tiered_letter_density_sentences() {
    /// Ten fourteen-letter words: 14 words is the guard floor, and this
    /// sentence has only 10, so it is never flagged.
    let short = ["extraordinario"; 10].join(" ") + ".";

    /// Fifteen five-letter words: per-sentence grade
    /// round(4.71*5 + 7.5 - 21.43) = round(9.62) = 10 -> hard.
    let hard = vec!["texto"; 15].join(" ") + ".";

    /// Twenty fourteen-letter words: round(4.71*14 + 10 - 21.43)
    /// = round(54.51) = 55 -> very hard.
    let very_hard = vec!["extraordinario"; 20].join(" ") + ".";

    /// The combined document grades 35 overall (very hard) with exactly
    /// one hard and one very-hard sentence.
    let document = format!("Hola mundo. {short} {hard} {very_hard}");
    let report = review(&document, Language::English);
    assert_eq!(report.words, 47);
    assert_eq!(report.sentences, 4);
    assert_eq!(report.letters, 504);
    assert_eq!(report.grade, 35);
    assert_eq!(report.rank, Rank::VeryHard);
    assert_eq!(report.hard_sentences, 1);
    assert_eq!(report.very_hard_sentences, 1);

    /// Direct tier check: the 10x14 case returns (0, 0).
    let short_sentence = vec![["extraordinario"; 10].join(" ") + "."];
    assert_eq!(flagged_sentences(&short_sentence), (0, 0));

    /// Direct tier check: a 14-word 14-letter sentence clears the guard
    /// and grades >= 14, so it is very hard.
    let guard_edge = vec![["extraordinario"; 14].join(" ") + "."];
    assert_eq!(flagged_sentences(&guard_edge), (0, 1));
}

/// Code fences, inline spans, and link targets must not pollute the
/// metrics; bracket text survives stripping.
#[test]
fn document_with_code_and_links() {
    /// The mixed document: after stripping, only six prose words remain.
    let document = "Mira esto. [Guia](https://example.com/muy/largo/camino) util.\nUsa `este_comando_largo` hoy.\n```\ncodigo sin terminador que si contara explotaria las metricas\n```\n";
    let report = review(document, Language::English);
    assert_eq!(report.words, 6);
    assert_eq!(report.sentences, 3);
    assert_eq!(report.letters, 22);
    assert_eq!(report.grade, 0); // negative raw score clamps to 0
    assert_eq!(report.rank, Rank::Clear);
    assert_eq!(report.reading_time_seconds, 2); // ceil(6*60/250)

    /// A fenced block is removed wholesale, opener and closer included.
    assert_eq!(
        strip_markdown("antes\n```\ncodigo\n```\ndespues"),
        "antes\n\ndespues"
    );

    /// Inline span content disappears between the backtick pair.
    assert_eq!(strip_markdown("Usa `secreto` hoy"), "Usa  hoy");

    /// Link URL goes: the removed run is the spec's `](target)` through the
    /// matching closing paren, so the opening bracket and text remain.
    assert_eq!(strip_markdown("[Guia](https://example.com/x)"), "[Guia");
}

/// Short common-word documents grade below the floor and clamp to zero;
/// degenerate inputs never divide by zero.
#[test]
fn short_common_words_document() {
    /// Three two-word sentences: the raw ARI score is negative, so the
    /// grade clamps to 0.
    let report = review("Mira esto. Guia util. Usa hoy.", Language::Spanish);
    assert_eq!(report.grade, 0);
    assert_eq!(report.rank, Rank::Clear);

    /// The empty document grades 0.
    assert_eq!(ari(0.0, 0.0, 0.0), 0);
    /// Letterless but wordy: the spec's grade-0 SHALL covers it directly.
    assert_eq!(ari(0.0, 44.0, 1.0), 0);

    /// The zero-words guard prevents a division panic.
    assert_eq!(ari(1.0, 0.0, 1.0), 0);
}

/// Spanish inverted punctuation is neither a sentence break nor extra
/// letters, and the splitter treats every terminator uniformly.
#[test]
fn spanish_accents_document() {
    /// `¡` and `¿` create nothing; accents and punctuation add no
    /// letters, so the letter count matches the plain document.
    let report = review(
        "¡Hola mundo! Esto es una prueba simple. ¿Son diez palabras justas aqui dentro.",
        Language::from_code("es").unwrap(),
    );
    assert_eq!(report.words, 13);
    assert_eq!(report.sentences, 3);
    assert_eq!(report.letters, 61);
    assert_eq!(report.grade, 3);
    assert_eq!(report.rank, Rank::Clear);
    assert_eq!(report.language, Language::Spanish);

    /// Consecutive terminators (`...`, `?!`) are one break each.
    let fragments = split_sentences("Uno... Dos?! Tres");
    assert_eq!(fragments.len(), 3);

    /// A decimal like `3.14` splits by contract; the trailing
    /// unterminated fragment still counts.
    let decimal = split_sentences("3.14 continua.");
    assert_eq!(decimal.len(), 2);
}

/// Headings, emphasis, tables, and HTML are not special-cased: stripping
/// leaves them exactly as written, and they count as the prose they are.
#[test]
fn headings_emphasis_tables_and_html_count_as_prose() {
    /// No fences, no spans, no link targets — the stripper is a no-op here.
    let document = "# Title **bold**\n\n| a | b |\n\n<p>x</p>";
    assert_eq!(strip_markdown(document), document);

    /// Counts: 9 whitespace tokens (#, Title, **bold**, |, a, |, b, |,
    /// <p>x</p>); letters come from Title/bold/a/b/x and the two `p`s in
    /// the tags — 14 total; one unterminated fragment = one sentence.
    let report = review(document, Language::English);
    assert_eq!(report.words, 9);
    assert_eq!(report.letters, 14);
    assert_eq!(report.sentences, 1);
}
