//! Advisory checks for `kaya-review` (kaya-6wz RED skeleton).
//!
//! Purpose: hold the nine spec-pinned advisory checks and produce the
//! flat, ordered findings list — so a reviewer learns which word fired
//! which check and where it sits in the document hierarchy.
//!
//! Responsibilities: `check_paragraphs` walks every paragraph's
//! sentences and words, applies the nine rules, and returns findings
//! ordered by paragraph index, then sentence index, then word index,
//! then check kind (spec: Findings and suggestions coordinates).
//!
//! Rationale: RED phase pins the contract in `pub` docs and defers the
//! implementation to GREEN; the vocabularies and thresholds below are
//! verbatim from
//! `openspec/changes/add-review-hierarchy/specs/kaya-review/spec.md`
//! and are the GREEN-phase contract, not commentary.

use crate::findings::{CheckFinding, CheckKind};

/// Run the nine advisory checks over the paragraph texts and return the
/// flat findings list, ordered by paragraph index, then sentence index,
/// then word index, then check kind (`CheckKind::as_str` lexicographic
/// tie-break on identical coordinates).
///
/// The nine rules (spec, CONTRACT for GREEN — verbatim semantics):
///
/// - **Adverb**: one `adverb` finding per token ending in `ly` with
///   length at least 5 that is not in `early, holy, lonely, only,
///   ugly`.
/// - **Qualifier**: one `qualifier` finding per token in `quite,
///   rather, fairly, somewhat, slightly, mostly, largely, generally,
///   apparently, seemingly`.
/// - **Intensifier**: one `intensifier` finding per token in `very,
///   extremely, incredibly, highly, deeply, strongly, severely,
///   utterly, totally, absolutely`. The qualifier and intensifier
///   lists are disjoint, so one word is never double-flagged.
/// - **Weak-verb**: one `weak-verb` finding per token in `am, is, are,
///   was, were, be, been, being, has, have, had`.
/// - **Filler**: one `filler` finding per two-token sequence `there
///   is`, `there are`, `there was`, `there were`, `it is`, `it was`,
///   `that is`, `this is`, naming the FIRST token of the pair (its
///   word_index is the first token's).
/// - **Hidden-action**: one `hidden-action` finding per token of length
///   at least 6 ending in `tion`, `ment`, `ance`, `ence`, or `ity`.
/// - **Negative-indirect**: one `negative-indirect` finding per token
///   in `no, not, never, nothing, nobody, none, neither, nor, cannot,
///   don't, doesn't, didn't, won't, wouldn't, couldn't, shouldn't,
///   isn't, aren't, wasn't, weren't`.
/// - **Complex-word**: a word's syllable count is its lowercase
///   vowel-group runs (`aeiouy`), minus one when it ends in a silent
///   `e` (length > 2, final `e` after a consonant), minimum 1; one
///   `complex-word` finding per token with syllable count at least 4.
/// - **Passive-voice**: one `passive-voice` finding for each token from
///   `am, is, are, was, were, be, been, being` followed within the next
///   two tokens (distance 1 or 2) by a token ending in `ed` or in the
///   irregular participle list `born, built, bought, brought, caught,
///   chosen, done, driven, eaten, fallen, felt, found, given, gone,
///   heard, held, kept, known, left, lost, made, met, paid, put, read,
///   said, seen, sent, set, sold, spent, taken, taught, told,
///   written`. The finding names the be-verb token.
///
/// Coordinates: tokens are the whitespace-split words of each sentence
/// (0-based index within the sentence); sentence and paragraph indices
/// are 0-based. Matching is case-insensitive on the lowercased token;
/// the finding's `word` carries the token as written.
/// The qualifier vocabulary (spec, verbatim).
const QUALIFIERS: [&str; 10] = [
    "quite",
    "rather",
    "fairly",
    "somewhat",
    "slightly",
    "mostly",
    "largely",
    "generally",
    "apparently",
    "seemingly",
];

/// The intensifier vocabulary (spec, verbatim).
const INTENSIFIERS: [&str; 10] = [
    "very",
    "extremely",
    "incredibly",
    "highly",
    "deeply",
    "strongly",
    "severely",
    "utterly",
    "totally",
    "absolutely",
];

/// The weak-verb vocabulary (spec, verbatim).
const WEAK_VERBS: [&str; 11] = [
    "am", "is", "are", "was", "were", "be", "been", "being", "has", "have", "had",
];

/// The be-verb subset used by the passive-voice window scan.
const BE_VERBS: [&str; 8] = ["am", "is", "are", "was", "were", "be", "been", "being"];

/// The filler two-token sequences, by their first and second token.
const FILLERS: [(&str, &str); 8] = [
    ("there", "is"),
    ("there", "are"),
    ("there", "was"),
    ("there", "were"),
    ("it", "is"),
    ("it", "was"),
    ("that", "is"),
    ("this", "is"),
];

/// The hidden-action suffixes (spec, verbatim).
const HIDDEN_ACTION_SUFFIXES: [&str; 5] = ["tion", "ment", "ance", "ence", "ity"];

/// The negative-indirect vocabulary (spec, verbatim).
const NEGATIVE_INDIRECT: [&str; 20] = [
    "no",
    "not",
    "never",
    "nothing",
    "nobody",
    "none",
    "neither",
    "nor",
    "cannot",
    "don't",
    "doesn't",
    "didn't",
    "won't",
    "wouldn't",
    "couldn't",
    "shouldn't",
    "isn't",
    "aren't",
    "wasn't",
    "weren't",
];

/// The irregular participle list for the passive-voice window (spec,
/// verbatim).
const PARTICIPLES: [&str; 35] = [
    "born", "built", "bought", "brought", "caught", "chosen", "done", "driven", "eaten", "fallen",
    "felt", "found", "given", "gone", "heard", "held", "kept", "known", "left", "lost", "made",
    "met", "paid", "put", "read", "said", "seen", "sent", "set", "sold", "spent", "taken",
    "taught", "told", "written",
];

pub fn check_paragraphs(paragraphs: &[String]) -> Vec<CheckFinding> {
    let mut findings: Vec<CheckFinding> = Vec::new();
    for (p, paragraph) in paragraphs.iter().enumerate() {
        for (s, sentence) in crate::analysis::split_sentences(paragraph)
            .iter()
            .enumerate()
        {
            check_sentence(p as u64, s as u64, sentence, &mut findings);
        }
    }
    findings.sort_by(|a, b| {
        (
            a.paragraph_index,
            a.sentence_index,
            a.word_index,
            a.check.as_str(),
        )
            .cmp(&(
                b.paragraph_index,
                b.sentence_index,
                b.word_index,
                b.check.as_str(),
            ))
    });
    findings
}

/// Run the nine checks over one sentence's tokens, pushing findings with
/// the given coordinates. Cross-sentence ordering is fixed by
/// `check_paragraphs`' final sort.
fn check_sentence(
    paragraph_index: u64,
    sentence_index: u64,
    sentence: &str,
    findings: &mut Vec<CheckFinding>,
) {
    let tokens: Vec<&str> = sentence.split_whitespace().collect();
    let lower: Vec<String> = tokens.iter().map(|t| trim_and_lower(t)).collect();
    for (i, tok) in tokens.iter().enumerate() {
        let low = &lower[i];
        if let Some(check) = adverb(low) {
            push(findings, check, paragraph_index, sentence_index, i, tok);
        }
        if let Some(check) = set_member(low, &QUALIFIERS, CheckKind::Qualifier) {
            push(findings, check, paragraph_index, sentence_index, i, tok);
        }
        if let Some(check) = set_member(low, &INTENSIFIERS, CheckKind::Intensifier) {
            push(findings, check, paragraph_index, sentence_index, i, tok);
        }
        if let Some(check) = set_member(low, &WEAK_VERBS, CheckKind::WeakVerb) {
            push(findings, check, paragraph_index, sentence_index, i, tok);
        }
        if let Some(check) = set_member(low, &NEGATIVE_INDIRECT, CheckKind::NegativeIndirect) {
            push(findings, check, paragraph_index, sentence_index, i, tok);
        }
        if hidden_action(low) {
            push(
                findings,
                CheckKind::HiddenAction,
                paragraph_index,
                sentence_index,
                i,
                tok,
            );
        }
        if complex_word(low) {
            push(
                findings,
                CheckKind::ComplexWord,
                paragraph_index,
                sentence_index,
                i,
                tok,
            );
        }
        if BE_VERBS.contains(&low.as_str()) && is_passive(&lower, i) {
            push(
                findings,
                CheckKind::PassiveVoice,
                paragraph_index,
                sentence_index,
                i,
                tok,
            );
        }
    }
    // Filler pairs name the FIRST token; one finding per occurrence.
    for i in 0..lower.len().saturating_sub(1) {
        if FILLERS
            .iter()
            .any(|(a, b)| lower[i] == *a && lower[i + 1] == *b)
        {
            push(
                findings,
                CheckKind::Filler,
                paragraph_index,
                sentence_index,
                i,
                tokens[i],
            );
        }
    }
}

/// Push one finding with the given coordinates; `word` is the token as
/// written.
fn push(
    findings: &mut Vec<CheckFinding>,
    check: CheckKind,
    paragraph_index: u64,
    sentence_index: u64,
    word_index: usize,
    word: &str,
) {
    findings.push(CheckFinding {
        check,
        paragraph_index,
        sentence_index,
        word_index: word_index as u64,
        // The edge-trimmed token as written — no attached punctuation.
        word: word
            .trim_matches(|c: char| !c.is_alphanumeric())
            .to_string(),
    });
}

/// Adverb rule: ends with `ly`, length at least 5, not in the exception
/// list.
fn adverb(low: &str) -> Option<CheckKind> {
    if low.len() >= 5
        && low.ends_with("ly")
        && !["early", "holy", "lonely", "only", "ugly"].contains(&low)
    {
        Some(CheckKind::Adverb)
    } else {
        None
    }
}

/// The check kind when the lowercase token is in `set`.
fn set_member(low: &str, set: &[&str], check: CheckKind) -> Option<CheckKind> {
    if set.contains(&low) {
        Some(check)
    } else {
        None
    }
}

/// Hidden-action rule: length at least 6 and one of the nominalization
/// suffixes.
fn hidden_action(low: &str) -> bool {
    low.len() >= 6 && HIDDEN_ACTION_SUFFIXES.iter().any(|s| low.ends_with(s))
}

/// Passive rule: a participle (ends with `ed` or in the irregular list)
/// within the next two tokens.
fn is_passive(lower: &[String], i: usize) -> bool {
    (1..=2).any(|d| {
        lower
            .get(i + d)
            .is_some_and(|w| w.ends_with("ed") || PARTICIPLES.contains(&w.as_str()))
    })
}

/// Syllable count: maximal lowercase runs of `aeiouy`, minus one for a
/// silent trailing `e` (length > 2, final `e` after a consonant),
/// minimum 1.
fn syllables(low: &str) -> u64 {
    let vowels = ['a', 'e', 'i', 'o', 'u', 'y'];
    let mut runs = 0u64;
    let mut in_run = false;
    for c in low.chars() {
        if vowels.contains(&c) {
            if !in_run {
                runs += 1;
                in_run = true;
            }
        } else {
            in_run = false;
        }
    }
    let chars: Vec<char> = low.chars().collect();
    if chars.len() > 2
        && *chars.last().unwrap_or(&'\0') == 'e'
        && !vowels.contains(chars.get(chars.len() - 2).unwrap_or(&'\0'))
    {
        runs -= 1;
    }
    runs.max(1)
}

/// Complex-word rule: syllable count at least 4.
fn complex_word(low: &str) -> bool {
    syllables(low) >= 4
}

/// The token's matching key: non-alphanumeric characters trimmed from
/// both edges, then lowercased.
fn trim_and_lower(token: &str) -> String {
    token
        .trim_matches(|c: char| !c.is_alphanumeric())
        .to_lowercase()
}
