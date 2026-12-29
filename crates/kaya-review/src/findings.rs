//! Finding, suggestion, and divergence types (kaya-6wz / kaya-d7b).
//!
//! Purpose: let the extended `ReviewReport` carry `findings`,
//! `suggestions`, and `divergence`. kaya-6wz delivered the real
//! spec-pinned `CheckFinding`/`CheckKind` shapes; kaya-d7b replaces the
//! placeholder `Suggestion` struct with the real enum (split-sentence,
//! simplify-word) and adds `DivergenceNote`.

use crate::analysis::Rank;

/// One advisory finding with its full coordinates (spec: Findings and
/// suggestions coordinates).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckFinding {
    /// Which check fired.
    pub check: CheckKind,
    /// 0-based paragraph index.
    pub paragraph_index: u64,
    /// 0-based sentence index within its paragraph.
    pub sentence_index: u64,
    /// 0-based word index within the sentence.
    pub word_index: u64,
    /// The offending word, as written (not lowercased).
    pub word: String,
}

/// The nine advisory checks; `as_str` is the spec wire name.
/// No `Ord` derive: the contract ordering is `as_str()` lexicographic
/// (spec: Findings and suggestions coordinates), which differs from
/// declaration order — sort by `as_str()`, never by the enum.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CheckKind {
    Adverb,
    Qualifier,
    Intensifier,
    WeakVerb,
    Filler,
    HiddenAction,
    NegativeIndirect,
    ComplexWord,
    PassiveVoice,
}

impl CheckKind {
    /// The spec wire name for this check.
    pub fn as_str(self) -> &'static str {
        match self {
            CheckKind::Adverb => "adverb",
            CheckKind::Qualifier => "qualifier",
            CheckKind::Intensifier => "intensifier",
            CheckKind::WeakVerb => "weak-verb",
            CheckKind::Filler => "filler",
            CheckKind::HiddenAction => "hidden-action",
            CheckKind::NegativeIndirect => "negative-indirect",
            CheckKind::ComplexWord => "complex-word",
            CheckKind::PassiveVoice => "passive-voice",
        }
    }
}

/// One mechanical fix suggestion (spec: Split selection and measured
/// effect / Word-candidate suggestions). No rewrites, no synonyms.
#[derive(Debug, Clone, PartialEq)]
pub enum Suggestion {
    /// Split a flagged sentence at `after_word` (1-based token position).
    SplitSentence {
        paragraph_index: u64,
        sentence_index: u64,
        after_word: u64,
        from: Rank,
        to_left: Rank,
        to_right: Rank,
    },
    /// A long-word candidate named for letters-per-word-driven sentences.
    SimplifyWord {
        paragraph_index: u64,
        sentence_index: u64,
        word: String,
        letters: u64,
    },
}

impl Suggestion {
    /// The spec wire name. Contract ordering is by this string
    /// ("simplify-word" < "split-sentence").
    pub fn as_str(&self) -> &'static str {
        match self {
            Suggestion::SplitSentence { .. } => "split-sentence",
            Suggestion::SimplifyWord { .. } => "simplify-word",
        }
    }
}

/// Document-vs-paragraph band disagreement, as a reportable fact
/// (spec: Document-paragraph divergence note).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DivergenceNote {
    pub document_grade: u64,
    pub paragraph_indices: Vec<u64>,
    pub paragraph_grades: Vec<u64>,
}
