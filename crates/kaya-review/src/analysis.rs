//! Readability analysis core for `kaya-review`.
//!
//! Purpose: turn one document into the review report — the nine shipped
//! metrics (markdown-aware prose extraction, counting, the Automated
//! Readability Index grade, its presentation band, per-sentence
//! difficulty tiers) plus the paragraph hierarchy and diagnostics.
//!
//! Responsibilities: `review` (the whole pipeline), plus its exposed steps:
//! `strip_markdown`, `split_sentences`, `ari`, `rank`, and
//! `flagged_sentences`.
//!
//! Rationale: keeping each step a pure, separately testable function lets
//! the GREEN phase implement the spec verbatim and lets fixture tests pin
//! every intermediate contract, not just the composite report.

use crate::findings::{CheckFinding, DivergenceNote, Suggestion};
use crate::hierarchy::ParagraphReport;
use crate::language::Language;

/// The review report: the nine shipped fields per spec, plus the
/// paragraph hierarchy, advisory findings, and mechanical suggestions
/// (the latter two filled by kaya-6wz / kaya-d7b).
#[derive(Debug, Clone, PartialEq)]
pub struct ReviewReport {
    /// Alphanumeric characters counted after markdown stripping
    /// (`char::is_alphanumeric`, including digits and accented letters).
    pub letters: u64,
    /// Whitespace-delimited tokens counted after markdown stripping;
    /// attached punctuation stays part of the token.
    pub words: u64,
    /// Sentence fragments produced by `split_sentences`.
    pub sentences: u64,
    /// Ceiling of `words * 60 / 250` (250 wpm reading speed).
    pub reading_time_seconds: u64,
    /// The ARI grade from `ari` (never negative).
    pub grade: u64,
    /// The presentation band over the grade.
    pub rank: Rank,
    /// Sentences flagged hard (grade 10..14 at sentences = 1).
    pub hard_sentences: u64,
    /// Sentences flagged very hard (grade >= 14 at sentences = 1).
    pub very_hard_sentences: u64,
    /// The language profile the document was analyzed with.
    pub language: Language,
    /// The blank-line-delimited paragraph hierarchy (always computed).
    pub paragraphs: Vec<ParagraphReport>,
    /// Advisory findings (kaya-6wz fills the checks).
    pub findings: Vec<CheckFinding>,
    /// Mechanical fix suggestions (kaya-d7b fills the fixes).
    pub suggestions: Vec<Suggestion>,
    /// Document-vs-paragraph divergence note (kaya-d7b fills the fact).
    pub divergence: Option<DivergenceNote>,
}

/// Presentation bands over the ARI grade.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rank {
    /// Grade <= 6.
    Clear,
    /// Grade 7-9.
    Moderate,
    /// Grade 10-12.
    Hard,
    /// Grade >= 13.
    VeryHard,
}

impl Rank {
    /// Wire code: "clear" | "moderate" | "hard" | "very-hard".
    pub fn as_str(self) -> &'static str {
        match self {
            Rank::Clear => "clear",
            Rank::Moderate => "moderate",
            Rank::Hard => "hard",
            Rank::VeryHard => "very-hard",
        }
    }
}

/// Analyze one document: markdown-aware prose extraction, counting,
/// grade, rank, and per-sentence tiers.
///
/// Pipeline: strip markdown, split sentences, count words/letters on the
/// stripped prose, compute the grade via `ari`, band it via `rank`, and
/// flag sentence tiers via `flagged_sentences`. Reading time is
/// `ceil(words * 60 / 250)` seconds.
pub fn review(text: &str, language: Language) -> ReviewReport {
    let prose = strip_markdown(text);
    let words = prose.split_whitespace().count() as u64;
    let letters = prose.chars().filter(|c: &char| c.is_alphanumeric()).count() as u64;
    let (mut paragraph_reports, paragraph_texts) = crate::hierarchy::paragraphs_with_texts(&prose);
    let findings = crate::checks::check_paragraphs(&paragraph_texts);
    // Back-fill each sentence's flat finding indices, appended in flat
    // order (spec: Findings and suggestions coordinates).
    let mut by_sentence: Vec<Vec<Vec<usize>>> = paragraph_reports
        .iter()
        .map(|p| vec![Vec::new(); p.sentence_reports.len()])
        .collect();
    for (idx, f) in findings.iter().enumerate() {
        if let Some(slot) = by_sentence
            .get_mut(f.paragraph_index as usize)
            .and_then(|par| par.get_mut(f.sentence_index as usize))
        {
            slot.push(idx);
        }
    }
    for (p, par) in paragraph_reports.iter_mut().enumerate() {
        for (s, sr) in par.sentence_reports.iter_mut().enumerate() {
            sr.findings = std::mem::take(&mut by_sentence[p][s]);
        }
    }
    let frags = split_sentences(&prose);
    let grade = ari(letters as f64, words as f64, frags.len() as f64);
    let suggestions = crate::suggestions::suggestions(&paragraph_reports, &paragraph_texts);
    let divergence = crate::suggestions::divergence(grade, &paragraph_reports);
    // Shipped whole-prose semantics for the nine fields (the pass-to-pass
    // contract): they equal the paragraph sums whenever every fragment
    // terminates within its paragraph; an unterminated paragraph keeps the
    // shipped count while the paragraph values show the split.
    let sentences = frags.len() as u64;
    let tiers = flagged_sentences(&frags);
    let hard_sentences = tiers.0;
    let very_hard_sentences = tiers.1;
    ReviewReport {
        letters,
        words,
        sentences,
        reading_time_seconds: (words * 60).div_ceil(250),
        grade,
        rank: rank(grade),
        hard_sentences,
        very_hard_sentences,
        language,
        paragraphs: paragraph_reports,
        findings,
        suggestions,
        divergence,
    }
}

/// Remove fenced code blocks, inline code spans, and link/image targets,
/// keeping bracketed text. Headings/emphasis/tables/HTML are NOT
/// special-cased.
///
/// Rules:
/// - Fenced code block: a line whose first non-whitespace characters are
///   three backticks opens a fence; the opener and its matching closer
///   are dropped with everything between them. An unclosed fence drops
///   its remaining tail.
/// - Inline code span: the content between each even/odd backtick pair is
///   removed; an unpaired trailing backtick is dropped with the content
///   after it.
/// - Link/image target: the `](target)` run is removed through the
///   matching closing paren; the bracketed text survives (e.g. `[Guia`
///   from `[Guia](url)`).
pub fn strip_markdown(text: &str) -> String {
    // Line pass: a fenced block (opener, content, closer) collapses to one
    // empty line so the surrounding line structure survives; an unclosed
    // fence drops its tail with the opener.
    let mut lines: Vec<String> = Vec::new();
    let mut in_fence = false;
    for line in text.lines() {
        if line.trim_start().starts_with("```") {
            if in_fence {
                lines.push(String::new());
            }
            in_fence = !in_fence;
            continue;
        }
        if !in_fence {
            lines.push(line.to_string());
        }
    }
    let out = lines.join("\n");
    // Inline code spans: drop content between each even/odd backtick pair,
    // and drop an unpaired trailing backtick with what follows it.
    let mut span_out = String::new();
    let mut in_span = false;
    for ch in out.chars() {
        if ch == '`' {
            in_span = !in_span;
        } else if !in_span {
            span_out.push(ch);
        }
    }
    // Link/image targets: `](target)` removed through the matching `)`.
    let mut result = String::new();
    let bytes = span_out.as_bytes();
    let mut skip_to: Option<usize> = None;
    for (idx, ch) in span_out.char_indices() {
        if skip_to.is_some_and(|end| idx < end) {
            continue;
        }
        if ch == ']' && bytes.get(idx + 1) == Some(&b'(') {
            let mut depth = 1usize;
            let mut end = None;
            for (j, &b) in bytes[idx + 2..].iter().enumerate() {
                match b {
                    b'(' => depth += 1,
                    b')' => {
                        depth -= 1;
                        if depth == 0 {
                            end = Some(idx + 2 + j + 1);
                            break;
                        }
                    }
                    _ => {}
                }
            }
            if let Some(end) = end {
                skip_to = Some(end);
                continue;
            }
        }
        result.push(ch);
    }
    result
}

/// Split on `.`, `!`, `?`, `…`; consecutive terminators are one break;
/// empty fragments discarded; a trailing unterminated fragment counts.
///
/// By contract a decimal like `3.14` splits (every `.` terminates); no
/// numeric exception exists.
pub fn split_sentences(prose: &str) -> Vec<String> {
    let mut sentences = Vec::new();
    let mut current = String::new();
    let mut last_was_terminator = false;
    for ch in prose.chars() {
        if matches!(ch, '.' | '!' | '?' | '…') {
            last_was_terminator = true;
            continue;
        }
        if last_was_terminator {
            if !current.trim().is_empty() {
                sentences.push(current.trim().to_owned());
            }
            current.clear();
            last_was_terminator = false;
        }
        current.push(ch);
    }
    if !current.trim().is_empty() {
        sentences.push(current.trim().to_owned());
    }
    sentences
}

/// ARI grade: max(round-half-away-from-zero(4.71*L/W + 0.5*W/S - 21.43), 0)
/// computed in f64; empty or letterless documents grade 0.
///
/// The zero-words guard prevents division by zero: `L/W` is 0 when `W`
/// is 0. The result clamps at 0 (a negative raw score grades 0).
pub fn ari(letters: f64, words: f64, sentences: f64) -> u64 {
    if words == 0.0 || sentences == 0.0 || letters == 0.0 {
        return 0;
    }
    let raw = 4.71 * letters / words + 0.5 * words / sentences - 21.43;
    raw.round().max(0.0) as u64
}

/// Band lookup: clear <=6, moderate 7-9, hard 10-12, very-hard >=13.
pub fn rank(grade: u64) -> Rank {
    match grade {
        0..=6 => Rank::Clear,
        7..=9 => Rank::Moderate,
        10..=12 => Rank::Hard,
        _ => Rank::VeryHard,
    }
}

/// Per-sentence tiers behind the minimum-words guard: a sentence with
/// fewer than 14 words is never flagged; >=14 words grades at
/// sentences=1 — grade >=14 flags very-hard, grade >=10 and <14 flags
/// hard. Tiers are separate and non-cumulative. Returns (hard, very_hard).
///
/// Letters per sentence are counted with the same rule as the document
/// count (`char::is_alphanumeric`); words are whitespace-delimited tokens.
pub fn flagged_sentences(sentences: &[String]) -> (u64, u64) {
    let mut hard = 0u64;
    let mut very_hard = 0u64;
    for sentence in sentences {
        let words = sentence.split_whitespace().count();
        if words < 14 {
            continue;
        }
        let letters: usize = sentence
            .chars()
            .filter(|c: &char| c.is_alphanumeric())
            .count();
        let grade = ari(letters as f64, words as f64, 1.0);
        if grade >= 14 {
            very_hard += 1;
        } else if grade >= 10 {
            hard += 1;
        }
    }
    (hard, very_hard)
}
