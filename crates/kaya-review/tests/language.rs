//! Integration tests for the `kaya-review` language machinery.
//!
//! These pin the public surface: profile codes, spec-pinned stopword sets,
//! stopword-scoring detection, and the labeled unsupported-language failure.
//!
//! Statement-level `///` annotation comments satisfy sad's channel rule;
//! they attach to no item, so the unused-doc-comments lint is off here.
#![allow(unused_doc_comments)]

use kaya_review::{Language, LanguageError};

/// Detection is deterministic: the profile with the higher stopword hit
/// count wins, ties (including zero hits) resolve to English.
#[test]
fn stopword_contrasted_documents() {
    /// Spanish-heavy document: edge trimming of `¡`/`.` and Unicode
    /// lowercasing of `ES` feed the token matcher.
    let es_heavy = "¡El gato ES negro y el perro es leal. La casa es grande y el sol es caliente.";
    assert_eq!(Language::detect(es_heavy), Language::Spanish);

    /// English-heavy document: many `en` stopword hits.
    let en_heavy = "The cat is black and the dog is loyal. This house is big and it is new.";
    assert_eq!(Language::detect(en_heavy), Language::English);

    /// Tie document: one hit per profile resolves to English.
    assert_eq!(Language::detect("the el"), Language::English);

    /// Signal-less document: zero hits in both sets resolves to English.
    assert_eq!(Language::detect("Hola mundo cruel"), Language::English);
}

/// Explicit selection parses codes to profiles: "en" is English, "es" is
/// Spanish (the auto-detect override wiring is the CLI's, kaya-h9g).
#[test]
fn codes_parse_to_profiles() {
    /// "en" parses to the English profile with its code.
    let en = Language::from_code("en").unwrap();
    assert_eq!(en, Language::English);
    assert_eq!(en.code(), "en");

    /// "es" parses to the Spanish profile with its code.
    let es = Language::from_code("es").unwrap();
    assert_eq!(es, Language::Spanish);
    assert_eq!(es.code(), "es");
}

/// A stopword is only a signal when BOTH edge-trimming and Unicode
/// lowercasing run: each document scores exactly one edge-cased `es` hit,
/// so any mutant that drops either transformation flips the winner to the
/// English tie default.
#[test]
fn cased_and_punctuated_stopwords_score() {
    /// Right-trim + lowercase: `ES.` must trim and case-fold to the `es`
    /// stopword, outscoring the empty `en` set.
    assert_eq!(Language::detect("ES."), Language::Spanish);

    /// Left-trim + lowercase: `¡ES` must trim its inverted-punctuation edge
    /// and case-fold likewise.
    assert_eq!(Language::detect("¡ES"), Language::Spanish);
}

/// Unknown codes refuse: the failure carries the stable label and names the
/// code in its message.
#[test]
fn foreign_language_code() {
    /// An unshipped profile code is rejected.
    let err = Language::from_code("fr").unwrap_err();
    assert_eq!(
        err,
        LanguageError::UnsupportedLanguage { code: "fr".into() }
    );
    assert_eq!(err.label(), "unsupported-language");

    /// The Display message names the offending code.
    assert!(
        err.to_string().contains("fr"),
        "Display message must name the code: {}",
        err
    );

    /// "auto" is a CLI-level concept, not a shipped profile code.
    let auto = Language::from_code("auto").unwrap_err();
    assert_eq!(auto.label(), "unsupported-language");
}

/// Every stopword is a language signal, never a neutral one: the shipped
/// sets are disjoint.
#[test]
fn stopword_sets_are_disjoint() {
    for en in Language::English.stopwords() {
        /// An English stopword must never appear in the Spanish set.
        assert!(
            !Language::Spanish.stopwords().contains(en),
            "stopword {en:?} appears in both shipped sets"
        );
    }
}
