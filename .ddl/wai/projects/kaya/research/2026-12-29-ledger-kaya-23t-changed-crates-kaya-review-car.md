---
tags: [pipeline-run:tdd-ro5u-2026-12-29-kaya-23t-kaya-review-language-profiles, pipeline-step:quality-ledger]
---

LEDGER kaya-23t — Changed: crates/kaya-review/{Cargo.toml,src/lib.rs,src/language.rs,tests/language.rs} (new zero-dep crate: Language en/es profiles, detect, from_code, unsupported-language refusal + red-first tests, per spec requirements Language profiles/resolution/extensibility); root Cargo.toml ([workspace] members, nothing else). Verified: cargo test -p kaya-review RED 4/4 failed (todo!() panics, no setup breakage) -> GREEN 4/4 pass -> post-fix 4/4 pass; cargo check -p kaya-vibes clean (root regression, note: spec is -p kaya-vibes not -p kaya); cargo clippy -p kaya-review --all-targets --all-features -D warnings clean; cargo fmt --check clean; openspec validate --changes --strict 11 passed 0 failed; ah check --changes add-review-command exit 0, 18 scenarios structural/no-toml (correspondence runners owned by task 4.1/kaya-5q5, not this ticket); full root suite + just ci runs at ship-close gate. Review: RO5U READY critical 0; CLAR-001 fixed (stale phase note in doc), CLAR-002 fixed (test renamed codes_parse_to_profiles, doc matches body), EXCL-001 deferred (data-driven detect when third profile lands; reviewer guidance).

Risks: none known in-slice. Open by delegation: ah correspondence runners for
add-review-command are task 4.1 (kaya-5q5); tasks.md 1.1 stays unticked until
kaya-ju5 lands the analysis surface. Publish hygiene: root [package] exclude
now lists "crates" (whole-changeset review EXCL-001, fixed).

Next: record the whole-changeset RO5U review artifact (process-slice EDGE-001
fix); approve ship-close; single feature commit (crates/, Cargo.toml,
Cargo.lock, .ddl state incl. beads export); push stays user-authorized.
