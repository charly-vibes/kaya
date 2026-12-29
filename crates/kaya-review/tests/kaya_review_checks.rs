//! Advisory-check tests for kaya-6wz (RED phase).
//!
//! Purpose: pin the nine advisory checks and the flat findings ordering
//! through the public `review(...)` surface only — every test carries
//! presence assertions against `report.findings`, so all nine fail while
//! the core still ships `findings: Vec::new()` (RED) and pass once GREEN
//! wires `checks::check_paragraphs` into `review`.
//!
//! Responsibilities: one spec scenario per test, snake_cased from the
//! ADDED requirements "Adverb detection" through "Findings and
//! suggestions coordinates" in
//! `openspec/changes/add-review-hierarchy/specs/kaya-review/spec.md`.
//!
//! Rationale: the spec is authority; every expected word index below is
//! hand-computed from whitespace tokenization (tokens as written,
//! punctuation attached) and pinned so GREEN cannot drift.

#![allow(unused_doc_comments)]

use kaya_review::{CheckFinding, CheckKind, Language, review};

/// Hand-computed helper: the adverb fixture. Tokens: She(0) quickly(1)
/// and(2) only(3) spoke(4) early(5). `quickly` ends in `ly`, length 7,
/// no exception -> fires. `only` (exception, also short) and `early`
/// (exception) never fire.
#[test]
fn adverb_rule_and_exceptions() {
    let prose = "She quickly and only spoke early.";
    let report = review(prose, Language::English);
    let adverbs: Vec<&CheckFinding> = report
        .findings
        .iter()
        .filter(|f| f.check == CheckKind::Adverb)
        .collect();
    assert_eq!(adverbs.len(), 1, "exactly one adverb finding: {adverbs:?}");
    assert_eq!(adverbs[0].word, "quickly");
    assert_eq!(adverbs[0].paragraph_index, 0);
    assert_eq!(adverbs[0].sentence_index, 0);
    assert_eq!(adverbs[0].word_index, 1);
}

/// Hand-computed helper: tokens Very(0) quickly(1) it(2) was(3)
/// quite(4) clear(5). `very` is on the intensifier list only; the
/// qualifier and intensifier lists are disjoint. (`it was` also fills,
/// `was` is a weak verb — one finding per check, never doubled.)
#[test]
fn disjoint_lists_never_double_flag() {
    let prose = "Very quickly it was quite clear.";
    let report = review(prose, Language::English);
    let very: Vec<&CheckFinding> = report
        .findings
        .iter()
        .filter(|f| f.word.to_lowercase() == "very")
        .collect();
    assert_eq!(very.len(), 1, "exactly one finding names `very`");
    assert_eq!(very[0].check, CheckKind::Intensifier);
    assert_eq!(very[0].word_index, 0);
    assert_eq!(
        report
            .findings
            .iter()
            .filter(|f| f.check == CheckKind::Qualifier)
            .count(),
        1,
        "`quite` still qualifies"
    );
    assert!(
        report
            .findings
            .iter()
            .any(|f| f.word.to_lowercase() == "quite"
                && f.check == CheckKind::Qualifier
                && f.word_index == 4),
        "qualifier finding for quite at word index 4"
    );
}

/// Hand-computed helper: tokens He(0) is(1) here(2) and(3) they(4)
/// had(5) left(6). Weak verbs: is(1), had(5). `left` is an irregular
/// participle for passive-voice, NOT a weak verb.
#[test]
fn weak_verbs_are_named() {
    let prose = "He is here and they had left.";
    let report = review(prose, Language::English);
    let weak: Vec<(u64, &str)> = report
        .findings
        .iter()
        .filter(|f| f.check == CheckKind::WeakVerb)
        .map(|f| (f.word_index, f.word.as_str()))
        .collect();
    assert_eq!(weak.len(), 2, "exactly two weak-verb findings: {weak:?}");
    assert!(weak.contains(&(1, "is")));
    assert!(weak.contains(&(5, "had")));
    assert!(
        report
            .findings
            .iter()
            .all(|f| !(f.check == CheckKind::WeakVerb && f.word == "left")),
        "`left` is not a weak verb"
    );
}

/// Hand-computed helper: tokens There(0) is(1) a(2) chance(3) it(4)
/// was(5) missed(6) and(7) that(8) is(9) fine(10). Filler sequences:
/// `there is` (first token There, index 0), `it was` (it, 4), `that is`
/// (that, 8) — each named by its FIRST token. (`was` at 5 is also a
/// weak verb and, adjacent to `missed`, a passive be-verb.)
#[test]
fn filler_sequences_named_by_first_token() {
    let prose = "There is a chance it was missed and that is fine.";
    let report = review(prose, Language::English);
    let fillers: Vec<(u64, &str)> = report
        .findings
        .iter()
        .filter(|f| f.check == CheckKind::Filler)
        .map(|f| (f.word_index, f.word.as_str()))
        .collect();
    assert_eq!(
        fillers.len(),
        3,
        "exactly three filler findings: {fillers:?}"
    );
    assert!(fillers.contains(&(0, "There")));
    assert!(fillers.contains(&(4, "it")));
    assert!(fillers.contains(&(8, "that")));
}

/// Hand-computed helper: tokens The(0) generation(1) decided(2)
/// unity(3) matters(4). `generation` has length 10 >= 6 and ends in
/// `tion` -> hidden-action; `unity` (length 5 < 6) never fires despite
/// ending in `ity`. (`generation` additionally fires complex-word —
/// two findings for one word, different checks — asserted elsewhere.)
#[test]
fn hidden_action_length_floor() {
    let prose = "The generation decided unity matters.";
    let report = review(prose, Language::English);
    let hidden: Vec<(u64, &str)> = report
        .findings
        .iter()
        .filter(|f| f.check == CheckKind::HiddenAction)
        .map(|f| (f.word_index, f.word.as_str()))
        .collect();
    assert_eq!(
        hidden.len(),
        1,
        "exactly one hidden-action finding: {hidden:?}"
    );
    assert_eq!(hidden[0], (1, "generation"));
    assert!(
        report
            .findings
            .iter()
            .any(|f| f.check == CheckKind::ComplexWord && f.word == "generation"),
        "a word may fire two different checks"
    );
}

/// Hand-computed helper: tokens Do(0) not(1) say(2) they(3) cannot(4)
/// and(5) never(6) will(7). Tokens are lowercased for matching, so
/// `Do` is not on the list while `not` is. Negations: not(1),
/// cannot(4), never(6).
#[test]
fn negations_are_named() {
    let prose = "Do not say they cannot and never will.";
    let report = review(prose, Language::English);
    let negations: Vec<(u64, &str)> = report
        .findings
        .iter()
        .filter(|f| f.check == CheckKind::NegativeIndirect)
        .map(|f| (f.word_index, f.word.as_str()))
        .collect();
    assert_eq!(negations.len(), 3, "exactly three negations: {negations:?}");
    assert!(negations.contains(&(1, "not")));
    assert!(negations.contains(&(4, "cannot")));
    assert!(negations.contains(&(6, "never")));
    assert!(
        report
            .findings
            .iter()
            .all(|f| !(f.check == CheckKind::NegativeIndirect && f.word == "Do")),
        "`Do` is not a negation"
    );
}

/// Hand-computed helper: tokens Generation(0) came(1) to(2) note(3)
/// the(4) movable(5) boundary(6). Syllable groups: `generation`
/// e,e,a,io = 4 -> fires. `note` o,e minus silent e = 1; `movable`
/// mov-a-ble = 3, ends in silent e -> 2; `boundary` ou,a,y = 3 — all
/// below 4. (`generation` also fires hidden-action; filtered here.)
#[test]
fn syllable_rule_with_silent_e_subtraction() {
    let prose = "Generation came to note the movable boundary.";
    let report = review(prose, Language::English);
    let complex: Vec<(u64, &str)> = report
        .findings
        .iter()
        .filter(|f| f.check == CheckKind::ComplexWord)
        .map(|f| (f.word_index, f.word.as_str()))
        .collect();
    assert_eq!(complex.len(), 1, "exactly one complex-word: {complex:?}");
    assert_eq!(complex[0], (0, "Generation"));
}

/// Hand-computed helper: tokens The(0) contract(1) was(2) taken(3)
/// and(4) it(5) was(6) hastily(7) taken(8) again,(9) though(10) it(11)
/// was(12) not(13) yet(14) finished.(15). The be-verb window is
/// distances 1 and 2: was(2)->taken(3) adjacent, was(6)->hastily(7)->
/// taken(8) at distance 2, both fire naming `was`. was(12) reaches
/// `finished` only at distance 3 — outside the window, no finding.
#[test]
fn adjacent_and_one_apart_passives_fire() {
    let prose =
        "The contract was taken and it was hastily taken again, though it was not yet finished.";
    let report = review(prose, Language::English);
    let passives: Vec<u64> = report
        .findings
        .iter()
        .filter(|f| f.check == CheckKind::PassiveVoice)
        .map(|f| f.word_index)
        .collect();
    assert_eq!(
        passives.len(),
        2,
        "exactly two passive findings: {passives:?}"
    );
    assert!(passives.contains(&2));
    assert!(passives.contains(&6));
    assert!(
        !passives.contains(&12),
        "distance-3 participle stays outside the window"
    );
    assert!(
        report
            .findings
            .iter()
            .all(|f| f.check != CheckKind::PassiveVoice || f.word == "was"),
        "the finding names the be-verb token"
    );
}

/// Hand-computed helper. Paragraph 0, sentence 0: First(0) quickly(1)
/// here.(2) -> adverb quickly@1. Sentence 1: Second(0) very(1)
/// quickly(2) moved.(3) -> intensifier very@1, adverb quickly@2
/// (`moved` ends in `ed` but no be-verb precedes it). Paragraph 1,
/// sentence 0: A(0) quiet(1) third.(2) -> nothing. Sentence 1:
/// It(0) is(1) quite(2) slow(3) and(4) quietly(5) done.(6) ->
/// filler It@0 (it is), weak-verb is@1, qualifier quite@2,
/// adverb quietly@5 (`done` is an irregular participle but no be-verb
/// sits within two tokens of it). The flat list is ordered by
/// paragraph, then sentence, then word index.
#[test]
fn coordinates_are_ordered_and_referenceable() {
    let prose = "First quickly here. Second very quickly moved.\n\nA quiet third. It is quite slow and quietly done.";
    let report = review(prose, Language::English);
    let coordinates: Vec<(u64, u64, u64, &str)> = report
        .findings
        .iter()
        .map(|f| {
            (
                f.paragraph_index,
                f.sentence_index,
                f.word_index,
                f.check.as_str(),
            )
        })
        .collect();
    let expected = vec![
        (0, 0, 1, "adverb"),
        (0, 1, 1, "intensifier"),
        (0, 1, 2, "adverb"),
        (1, 1, 0, "filler"),
        (1, 1, 1, "weak-verb"),
        (1, 1, 2, "qualifier"),
        (1, 1, 5, "adverb"),
    ];
    assert_eq!(coordinates, expected, "full ordered finding coordinates");
    /// The coordinates resolve back to the offending word as written.
    assert_eq!(report.findings[0].word, "quickly");
    assert_eq!(report.findings[3].word, "It");
}

/// Ordering ties on one word break by check `as_str` lexicographically
/// ("complex-word" < "hidden-action"), never by enum declaration order;
/// apostrophe negation forms survive edge trimming ("couldn't" keeps its
/// internal apostrophe, drops the trailing period).
#[test]
fn ordering_tie_break_and_apostrophe_negation() {
    /// "Generation" fires complex-word (4 vowel groups) AND hidden-action
    /// (length 10, ends in tion) at the same coordinates; "couldn't."
    /// fires negative-indirect with the period trimmed off.
    let report = review("We couldn't move. Generation matters.", Language::English);
    let same_word: Vec<&CheckFinding> = report
        .findings
        .iter()
        .filter(|f| f.word == "Generation")
        .collect();
    assert_eq!(same_word.len(), 2);
    assert_eq!(same_word[0].check.as_str(), "complex-word");
    assert_eq!(same_word[1].check.as_str(), "hidden-action");
    assert_eq!(same_word[0].word_index, same_word[1].word_index);
    let negation = report
        .findings
        .iter()
        .find(|f| f.check.as_str() == "negative-indirect")
        .expect("couldn't must fire negative-indirect");
    assert_eq!(negation.word, "couldn't");
    assert_eq!(negation.word_index, 1);
}
