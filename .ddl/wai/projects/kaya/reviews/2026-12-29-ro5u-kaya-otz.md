# Rule-of-5-Universal Review — kaya-otz (hierarchy core)

Date: 2026-12-29 · Reviewer: RO5U reviewer agent · Scope: crates/kaya-review
uncommitted diff (hierarchy.rs, findings.rs new; analysis.rs, lib.rs
modified; tests/kaya_review_hierarchy.rs new) + spec/design deltas.

## Verdict: READY

Zero critical, zero major. Convergence: Stage 2 and 5 converged, all
findings minor with verbatim-quote evidence. All behavioral contracts
verified against the spec: splitting rules traced rule-by-rule, driver
arithmetic hand-checked (4.71·(68/6)+3−21.43 = 34.95 → 35 → very-hard,
letters-per-word dominant), level-local fixture grades (17/0, document 3),
clamp/tier/zero-word semantics, shipped nine-field values, and the CLI
wire envelope (explicit field mapping — new fields do not leak pre-4.1).

## Findings (all minor, all accepted)

1. CLAR-001 — hierarchy.rs:112 stale wire-name comment (`sentences` →
   `sentence_reports`); invites a 4.1 collision.
2. EDGE-001 — the scoped rollup ruling (unterminated paragraph keeps the
   shipped whole-prose count) has zero test coverage; add a pin.
3. EDGE-002 — flagged tiers on paragraph rollups only asserted as 0/0;
   add a very-hard paragraph pin.
4. CLAR-002 — driver comment teaches wrong numbers (4.71·0.15 = 0.71,
   not 4.71·1); outcome unaffected.
5. CLAR-003 — analysis.rs module header still says "nine-field review
   report".

## Disposition

All five fixed in the fix step; EDGE-001/EDGE-002 as new tests pinning
the ruling and the tier rollup; CLAR-001/002/003 as doc corrections.
Re-verification after fixes: cargo test -p kaya-review, clippy -D
warnings, fmt, plus the full root suite for the pass-to-pass contract.
