//! Language profiles for the review core.
//!
//! Purpose: pin the shipped language profiles, their stopword sets, and the
//! detection and selection logic used to pick one for a document.
//!
//! Responsibilities: the `Language` enum (code, stopwords, `from_code`,
//! `detect`) and the labeled `LanguageError` failure type.
//!
//! Rationale: deterministic, spec-pinned stopword sets make detection and
//! scoring reproducible across CLI and wasm targets without any dependency.

/// The two shipped language profiles.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Language {
    English,
    Spanish,
}

impl Language {
    /// Profile code: "en" | "es".
    pub fn code(self) -> &'static str {
        match self {
            Language::English => "en",
            Language::Spanish => "es",
        }
    }

    /// The spec-pinned stopword set for this profile.
    pub fn stopwords(self) -> &'static [&'static str] {
        const ENGLISH: &[&str] = &[
            "the", "an", "and", "or", "but", "of", "to", "in", "on", "for", "with", "is", "are",
            "was", "were", "be", "this", "that", "it", "as", "at",
        ];
        const SPANISH: &[&str] = &[
            "el", "la", "los", "las", "un", "una", "unos", "unas", "y", "o", "pero", "de", "del",
            "en", "con", "por", "para", "es", "son", "que",
        ];
        match self {
            Language::English => ENGLISH,
            Language::Spanish => SPANISH,
        }
    }

    /// Explicit selection: parse a language code; unknown codes refuse.
    pub fn from_code(code: &str) -> Result<Language, LanguageError> {
        match code {
            "en" => Ok(Language::English),
            "es" => Ok(Language::Spanish),
            _ => Err(LanguageError::UnsupportedLanguage {
                code: code.to_string(),
            }),
        }
    }

    /// Stopword-scoring detection over prose.
    ///
    /// Algorithm: tokens are the prose's
    /// whitespace-delimited words, each trimmed of non-alphanumeric
    /// characters at BOTH edges (`char::is_alphanumeric`) and
    /// Unicode-lowercased (`str::to_lowercase`), then matched by exact
    /// equality against each profile's stopword set; the profile with the
    /// higher hit count wins; equal scores — including zero hits in both
    /// sets — resolve to `English`.
    pub fn detect(prose: &str) -> Language {
        let mut english_hits = 0;
        let mut spanish_hits = 0;
        for token in prose.split_whitespace() {
            let trimmed = token.trim_matches(|c: char| !c.is_alphanumeric());
            let lowered = trimmed.to_lowercase();
            if Language::English.stopwords().contains(&lowered.as_str()) {
                english_hits += 1;
            } else if Language::Spanish.stopwords().contains(&lowered.as_str()) {
                spanish_hits += 1;
            }
        }
        if spanish_hits > english_hits {
            Language::Spanish
        } else {
            Language::English
        }
    }
}

/// The core's labeled failure.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LanguageError {
    /// An unknown language code was requested.
    UnsupportedLanguage { code: String },
}

impl LanguageError {
    /// The stable failure label: "unsupported-language".
    pub fn label(&self) -> &'static str {
        "unsupported-language"
    }
}

impl std::fmt::Display for LanguageError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LanguageError::UnsupportedLanguage { code } => {
                write!(f, "unsupported language code: {code}")
            }
        }
    }
}

impl std::error::Error for LanguageError {}
