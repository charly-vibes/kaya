//! Finding and suggestion types (kaya-6wz / kaya-d7b).
//!
//! Purpose: let the extended `ReviewReport` carry `findings` and
//! `suggestions` fields. kaya-6wz delivered the real spec-pinned
//! `CheckFinding`/`CheckKind` shapes; kaya-d7b replaces the remaining
//! placeholder `Suggestion` struct with the real shape.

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

/// One mechanical fix suggestion (split-sentence, simplify-word, ...).
/// Placeholder: filled in by kaya-d7b.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Suggestion;
