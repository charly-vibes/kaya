//! Paragraph hierarchy for `kaya-review` (kaya-otz).
//!
//! Purpose: break the stripped prose into blank-line-delimited paragraphs
//! and, per sentence, expose the full readability detail — counts, grade
//! at sentences=1, difficulty tier, the pre-clamp raw score, and the
//! formula's own drivers — so a researcher learns which paragraph drags
//! the document and why a sentence grades the way it does.
//!
//! Responsibilities: `paragraphs` (paragraph splitting plus pure rollups),
//! `sentence_report` (per-sentence detail), and `drivers` (driver
//! dominance).
//!
//! Rationale: grades are level-local (each level applies the ARI formula
//! at its own counts) while counts trace back to the level below — exact
//! sums whenever every sentence fragment terminates within its paragraph,
//! with the document keeping the shipped whole-prose count otherwise.

use crate::analysis::{Rank, ari, rank};

/// One sentence's full detail.
///
/// Fields per spec: paragraph-local 0-based `index`, word and letter
/// counts, `grade` at sentences=1, the band over that grade, the tier
/// `flagged` (none | hard | very_hard), the pre-clamp `raw` score, and
/// `clamped` (true when the raw score was negative and the grade clamped
/// to 0), and `findings` — the flat finding indices belonging to this
/// sentence (appended in flat order, spec: Findings and suggestions
/// coordinates).
#[derive(Debug, Clone, PartialEq)]
pub struct SentenceReport {
    /// Paragraph-local 0-based sentence index.
    pub index: u64,
    /// Whitespace-delimited tokens in the sentence.
    pub words: u64,
    /// Alphanumeric characters (`char::is_alphanumeric`) in the sentence.
    pub letters: u64,
    /// ARI grade at sentences=1, clamped at 0.
    pub grade: u64,
    /// The presentation band over `grade`.
    pub rank: Rank,
    /// Difficulty tier behind the shipped 14-word guard.
    pub flagged: FlagStatus,
    /// Pre-clamp raw score: 4.71*L/W + 0.5*W/1 - 21.43.
    pub raw: f64,
    /// True when the raw score was negative and the grade clamped to 0.
    pub clamped: bool,
    /// The formula's own inputs and their dominance.
    pub drivers: Drivers,
    /// The flat finding indices belonging to this sentence (appended in
    /// flat order, spec: Findings and suggestions coordinates).
    pub findings: Vec<usize>,
}

/// Per-sentence difficulty tier behind the shipped 14-word guard:
/// fewer than 14 words never flags; 14 or more words flag hard at
/// grade >= 10 and very_hard at grade >= 14. Tiers are non-cumulative.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FlagStatus {
    /// Under the guard, or grade < 10.
    None,
    /// 14+ words, grade >= 10 (and < 14).
    Hard,
    /// 14+ words, grade >= 14.
    VeryHard,
}

/// The ARI formula's own inputs for one sentence, plus which input
/// dominates.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Drivers {
    /// Letters per word (`letters / words`; 0 when words is 0).
    pub letters_per_word: f64,
    /// Words per sentence — the sentence's word count.
    pub words_per_sentence: f64,
    /// Which driver term dominates the formula.
    pub dominant: DominantDriver,
}

/// Driver dominance: `letters_per_word` wins when
/// `4.71 * letters_per_word >= 0.5 * words_per_sentence`, else
/// `words_per_sentence`. A zero-word sentence reports
/// `letters_per_word`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DominantDriver {
    /// The letters-per-word term dominates.
    LettersPerWord,
    /// The words-per-sentence term dominates.
    WordsPerSentence,
}

/// One paragraph's shipped count metrics, its level-local grade, and its
/// sentences' reports.
///
/// Fields per spec: `index`, `letters`, `words`, `sentences` (count),
/// `grade` (ARI at the paragraph's own counts), `rank`,
/// `hard_sentences`, `very_hard_sentences`, and the sentence reports.
/// Document counts are exact sums of these; the document grade is the
/// whole-prose formula, never a mix of paragraph grades.
#[derive(Debug, Clone, PartialEq)]
pub struct ParagraphReport {
    /// Document-order 0-based paragraph index.
    pub index: u64,
    /// Alphanumeric characters in the paragraph.
    pub letters: u64,
    /// Whitespace-delimited tokens in the paragraph.
    pub words: u64,
    /// Sentence fragments in the paragraph.
    pub sentences: u64,
    /// ARI grade at the paragraph's own counts (level-local).
    pub grade: u64,
    /// The presentation band over `grade`.
    pub rank: Rank,
    /// Sentences in this paragraph flagged hard.
    pub hard_sentences: u64,
    /// Sentences in this paragraph flagged very hard.
    pub very_hard_sentences: u64,
    /// The paragraph's sentences in order (spec field name:
    /// `sentence_reports`).
    pub sentence_reports: Vec<SentenceReport>,
}

/// Split the prose into blank-line-delimited paragraphs.
///
/// A line empty after trimming ends a paragraph; consecutive blanks
/// collapse (a collapsed fenced block's single empty line ends a paragraph
/// the same way). Paragraph counts are the sums of their sentence reports;
/// grades are level-local (`ari(letters, words, sentences)` over the
/// paragraph's own counts).
pub fn paragraphs(prose: &str) -> Vec<ParagraphReport> {
    paragraphs_with_texts(prose).0
}

/// The single-pass paragraph build: paragraph reports plus the matching
/// paragraph texts, both indexed the same way (review needs both; the
/// coordinates of every finding refer to these indices).
pub fn paragraphs_with_texts(prose: &str) -> (Vec<ParagraphReport>, Vec<String>) {
    let mut reports = Vec::new();
    let mut texts = Vec::new();
    for block in blank_line_paragraphs(prose) {
        texts.push(block.clone());
        push_paragraph(&block, &mut reports);
    }
    (reports, texts)
}

/// The shared paragraph-splitting rule: a line empty after trimming ends
/// a paragraph; consecutive blanks collapse. Blocks that hold no sentence
/// fragment (a terminator-only block like `...`, a collapsed fence with no
/// prose) contribute nothing — every produced block IS a paragraph, so
/// report indices and text indices agree by construction.
fn blank_line_paragraphs(prose: &str) -> Vec<String> {
    let mut blocks = Vec::new();
    let mut block = String::new();
    for line in prose.lines() {
        if line.trim().is_empty() {
            if !block.is_empty() {
                blocks.push(std::mem::take(&mut block));
            }
        } else {
            if !block.is_empty() {
                block.push('\n');
            }
            block.push_str(line);
        }
    }
    if !block.is_empty() {
        blocks.push(block);
    }
    blocks.retain(|block| !crate::analysis::split_sentences(block).is_empty());
    blocks
}

/// Split the prose into blank-line-delimited paragraph texts.
///
/// The SAME splitting rule as `paragraphs` (kaya-6wz GREEN factors the
/// loop there so both share it): a line empty after trimming ends a
/// paragraph, consecutive blanks collapse, and the text between them is
/// the paragraph's raw text.
pub fn paragraph_texts(prose: &str) -> Vec<String> {
    blank_line_paragraphs(prose)
}
/// Grade and report one paragraph block (always sentence-bearing —
/// `blank_line_paragraphs` filtered the rest).
fn push_paragraph(block: &str, reports: &mut Vec<ParagraphReport>) {
    // Blocks from `blank_line_paragraphs` always hold sentence fragments.
    let frags = crate::analysis::split_sentences(block);
    let sentence_reports: Vec<SentenceReport> = frags
        .iter()
        .enumerate()
        .map(|(idx, frag)| sentence_report(idx as u64, frag))
        .collect();
    let letters = sentence_reports.iter().map(|s| s.letters).sum();
    let words = sentence_reports.iter().map(|s| s.words).sum();
    let sentences = sentence_reports.len() as u64;
    let grade = ari(letters as f64, words as f64, sentences as f64);
    reports.push(ParagraphReport {
        index: reports.len() as u64,
        letters,
        words,
        sentences,
        grade,
        rank: rank(grade),
        hard_sentences: sentence_reports
            .iter()
            .filter(|s| s.flagged == FlagStatus::Hard)
            .count() as u64,
        very_hard_sentences: sentence_reports
            .iter()
            .filter(|s| s.flagged == FlagStatus::VeryHard)
            .count() as u64,
        sentence_reports,
    });
}

/// One sentence's report: counts, grade at sentences=1, tier status
/// behind the shipped 14-word guard (a sentence with fewer than 14 words
/// is never flagged; 14+ words flag very_hard at grade >= 14, hard at
/// grade >= 10), the pre-clamp raw score
/// `4.71 * (letters / words) + 0.5 * (words / 1) - 21.43`, whether the
/// grade clamped (negative raw), and the drivers.
///
/// A zero-word sentence reports raw 0.0, clamped false, grade 0, and
/// dominant `LettersPerWord`.
pub fn sentence_report(index: u64, sentence: &str) -> SentenceReport {
    let words = sentence.split_whitespace().count() as u64;
    let letters = sentence
        .chars()
        .filter(|c: &char| c.is_alphanumeric())
        .count() as u64;
    let grade = ari(letters as f64, words as f64, 1.0);
    let raw = if words == 0 {
        0.0
    } else {
        4.71 * letters as f64 / words as f64 + 0.5 * words as f64 - 21.43
    };
    let flagged = if words < 14 {
        FlagStatus::None
    } else if grade >= 14 {
        FlagStatus::VeryHard
    } else if grade >= 10 {
        FlagStatus::Hard
    } else {
        FlagStatus::None
    };
    SentenceReport {
        index,
        words,
        letters,
        grade,
        rank: rank(grade),
        flagged,
        raw,
        clamped: raw < 0.0,
        drivers: drivers(letters as f64, words as f64),
        findings: Vec::new(),
    }
}

/// Driver dominance for one sentence's inputs: `letters_per_word` when
/// `4.71 * letters_per_word >= 0.5 * words_per_sentence`, else
/// `words_per_sentence`.
pub fn drivers(letters: f64, words: f64) -> Drivers {
    let letters_per_word = if words == 0.0 { 0.0 } else { letters / words };
    let dominant = if words == 0.0 || 4.71 * letters_per_word >= 0.5 * words {
        DominantDriver::LettersPerWord
    } else {
        DominantDriver::WordsPerSentence
    };
    Drivers {
        letters_per_word,
        words_per_sentence: words,
        dominant,
    }
}
