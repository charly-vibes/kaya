//! Placeholder finding and suggestion types (kaya-6wz / kaya-d7b RED).
//!
//! Purpose: let the extended `ReviewReport` carry `findings` and
//! `suggestions` fields before their machinery exists. Tickets kaya-6wz
//! (findings) and kaya-d7b (suggestions) replace these empty structs with
//! the real, spec-pinned shapes.

/// One advisory check hit (adverb, filler, complex-word, ...).
/// Placeholder: filled in by kaya-6wz.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CheckFinding;

/// One mechanical fix suggestion (split-sentence, simplify-word, ...).
/// Placeholder: filled in by kaya-d7b.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Suggestion;
