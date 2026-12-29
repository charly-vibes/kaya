//! Root of `kaya-review`: the standalone text-review capability core.
//!
//! Purpose: hold the zero-dependency language machinery and readability
//! metrics that the `kaya` CLI and wasm ports consume.
//!
//! Responsibilities: re-export the public surface of the core modules.
//!
//! Rationale: a standalone crate keeps the capability reusable and
//! wasm-portable without dragging CLI dependencies along.

pub mod analysis;
pub mod checks;
pub mod findings;
pub mod hierarchy;
pub mod language;
pub mod suggestions;

pub use analysis::{
    Rank, ReviewReport, ari, flagged_sentences, rank, review, split_sentences, strip_markdown,
};
pub use checks::check_paragraphs;
pub use findings::{CheckFinding, CheckKind, DivergenceNote, Suggestion};
pub use hierarchy::{
    DominantDriver, Drivers, FlagStatus, ParagraphReport, SentenceReport, drivers, paragraph_texts,
    sentence_report,
};
pub use language::{Language, LanguageError};
pub use suggestions::{divergence, suggestions};
