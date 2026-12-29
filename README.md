> *"Let me tell you about something*
> *Bigger than a big bamboo (Big bamboo)"*
> — Sumo, "Kaya"

# kaya

[![tracked with wai](https://img.shields.io/badge/tracked%20with-wai-blue)](https://github.com/charly-vibes/wai)
[![Release](https://github.com/charly-vibes/kaya/actions/workflows/release.yml/badge.svg)](https://github.com/charly-vibes/kaya/actions/workflows/release.yml)
[![License](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](LICENSE)

> A living record of exploration — kaya turns the artifacts a project already
> produces into continuously generated, human-owned documentation.
> **Why:** AI-assisted projects generate commits, tests, and decisions faster
> than anyone records them; hand-maintained wikis rot, so the record is
> compiled from artifacts the repository already has instead of authored.
> **Status:** [experimental](docs/src/status.md) · MVP-1 CLI implemented

Part of the [charly-vibes](https://github.com/charly-vibes) toolshed.

## When to use

- Use `kaya` when a repository's research record — what was tried, what it
  meant, what was decided — should be compiled continuously from artifacts
  the repo already produces (wai state, commits, test runs, authored notes).
- Use `kaya` when authored docs must cite evidence and stay honest about
  staleness: `check` flags authored blocks whose cited events changed, and
  acknowledgment is a recorded human act.
- Use `kaya` when a change set should be gated against the records it
  impacts (`kaya impact --range`, wired as a lefthook/CI gate).

**Don't use it when** you only need task workflow — use
[`wai`](https://github.com/charly-vibes/wai) instead (wai owns what to do
next; kaya owns what happened and what it meant). kaya assumes a git-tracked
repository and human-owned interpretation: it proposes, people conclude.

The overview — what kaya is, why it exists, and when to use it — is a
[compiled page](docs/public/overview.md) emitted from this repository's own
record that `kaya` compiles and verifies. Motivation, architecture and design
decisions live in the [book](docs/src/index.md).

## Install

The CLI is installed from this repository with a stable Rust toolchain
(1.89 or newer):

```sh
cargo install --git https://github.com/charly-vibes/kaya kaya-vibes
```

Publishing to crates.io is wired but runs only after maintainer authorization;
see [RELEASING.md](RELEASING.md) for the token, tag and verification steps.
The crates.io package is `kaya-vibes` (the bare name `kaya` belongs to an
unrelated crate); the installed command is still `kaya`.

## Quick start

```sh
kaya init          # → creates .kaya/ledger.jsonl, prints one JSON envelope
kaya import wai    # → appends observations from the .wai/ artifact tree
kaya import git    # → appends observations from recent commits
kaya build         # → compiles docs/research/ (index, overview, experiments)
kaya check         # → exit 0: projections match the ledger; 1: violations
```

## Common workflows

1. **Capture research as you work** — `kaya import wai && kaya import git` →
   the ledger grows; `kaya build` → `docs/research/` recompiles.
2. **Gate a change set** — `kaya check --index` (pre-commit, already wired
   via lefthook) and `kaya impact --range origin/main` (CI) → exit 0, or the
   list of impacted records and their obligations.
3. **Keep authored prose honest** — `kaya check` flags an authored block
   whose cited evidence changed → `kaya acknowledge <document> --block <name>
   --events <id>... --actor <you>` → records the human review, edits no
   bytes.

## Commands

| Command | What it does | When |
|---|---|---|
| `kaya init` | Create `.kaya/ledger.jsonl` | first run in a repo |
| `kaya status` | Event count, size, digest, pending proposals | orientation |
| `kaya import <adapter>` | Capture observations (`wai`, `git`, `test`, `turu`, `model`) | recording what happened |
| `kaya note` / `decision` / `finding` / `question` | Append one authored event | capturing judgment directly |
| `kaya build` | Compile `docs/research/` from the ledger | after importing |
| `kaya check` | Verify the record against projections without writing | before commit; `--index` reads the staged tree |
| `kaya impact --range <range>` | Gate a change set: impacted records + obligations | PR / CI gate |
| `kaya publish --out <dir>` | Compose the client-facing publication tree | sharing results |
| `kaya promote` / `kaya challenge` | Approve or contest a conclusion (`--actor`) | human conclusion flow |
| `kaya acknowledge` | Clear a stale authored block | cited evidence changed |
| `kaya explain` | Explain publication omissions + unblock paths | debugging output |
| `kaya doctest` | Run declared doctest contracts, record one fact | contract verification |
| `kaya disposition` | Record a human disposition for one impacted record | closing an impact |
| `kaya review <document>` | Analyze one markdown/text document: ARI grade, rank band, per-sentence hard/very-hard tiers, paragraph hierarchy, findings and mechanical suggestions (`--language auto\|en\|es`) | assessing prose quality |

The analysis core lives in the standalone `kaya-review` crate (workspace member, zero dependencies) and is wasm-portable: `just wasm-check` proves `wasm32-unknown-unknown` compiles in CI.

Beyond the shipped document metrics, the report carries a hierarchy and a
nine-check battery, all deterministic:

- **Paragraphs and sentences** — blank-line paragraphs each report their own
  counts and a level-local grade; sentences report raw and clamped grades
  (`clamped` when a negative raw score clamps to 0) and the formula's own
  drivers (`letters_per_word`, `words_per_sentence`, `dominant`).
  Document counts keep the whole-prose semantics and roll up through
  paragraphs to sentences.
- **Nine checks per sentence** — `adverb` (ly-words, with exceptions like
  `only`/`early`), `qualifier` and `intensifier` (disjoint word lists),
  `weak-verb`, `filler` (two-token openers like "there is", named by their
  first token), `hidden-action` (tion/ment/ance/ence/ity, 6+ letters),
  `negative-indirect` (negation words), `complex-word` (4+ syllables via
  vowel groups minus silent e), and `passive-voice` (be-verb plus an -ed
  or irregular participle within two tokens). Findings are one flat list
  ordered by paragraph, sentence, word, then kind; each sentence
  references the flat indices belonging to it.
- **Mechanical suggestions** — for a flagged sentence, `split-sentence`
  proposes one gap (punctuation first, then conjunctions) that strictly
  lowers the worse half's grade, and `simplify-word` names each 5+ letter
  word longest-first when `letters_per_word` dominates. No replacements
  are suggested.
- **Divergence note** — when a clear document (grade 9 or lower) averages
  out a hard paragraph (grade 10+), `divergence` names the offending
  paragraph indices and grades; absent otherwise.

**Breaking:** the JSON envelope's data object grows from nine keys to
fourteen — `document` plus the nine shipped metrics, now joined by
`paragraphs`, `findings`, `suggestions`, and `divergence`.

## Status

MVP-1, the static research compiler, is implemented: kaya imports observations
from artifacts a repository already has, appends them to an append-only
ledger, and recompiles a research dossier from that ledger.

```sh
kaya init                          # create .kaya/ledger.jsonl if absent
kaya status                        # event count, byte size, digest, pending proposals
kaya import wai                    # observe the .wai/ artifact tree
kaya import git                    # observe recent commits
kaya import test --report <path>    # observe one libtest JSONL run (stable-toolchain path: docs/src/status.md)
kaya import turu --bundle <bundle> --project <name>   # observe whisper entries from a turu bundle
kaya import model --file <seed>    # record research-structure events from JSONL
kaya build                         # compile docs/research (index + experiment reports)
kaya build --expect-digest <hex>   # refuse to build unless the ledger matches
kaya check                         # verify projections without writing
kaya check --index                 # verify the staged tree a hook would commit
kaya acknowledge <document> --block <name> --events <id>... --actor <name>
kaya promote <assertion> --actor <name>
kaya challenge <conclusion> --events <id>... --actor <name>
kaya ir --out docs/research        # print the document IR without writing
kaya publish --out docs/public     # compose the client-facing publication tree
kaya doctest --out docs/research   # run declared doctest contracts, record one fact
kaya supersede-doctest <document> --label <name> --actor <name>
kaya impact --range origin/main    # gate a change set: impacted records and obligations
kaya disposition <record> reviewed|waived --actor <name>
```

- The ledger lives at `.kaya/ledger.jsonl`: one `kaya.event/v0` record per
  line, append-only, plain JSONL that survives in git.
- `kaya build` compiles `docs/research/index.md`, one
  `docs/research/experiments/<key>.md` per experiment, the project-level
  `docs/research/overview.md` and `docs/research/understanding.md`, and the
  reuse-handoff reference documents; it rewrites only its own generated
  blocks, preserves authored bytes verbatim, and leaves a document absent
  when its kinds have no records. The research map's trailing count reports
  record events; `verification.*` bookkeeping is excluded so replaying an
  acknowledgment changes no bytes.
- `kaya check` recomputes both the research and publication trees without
  writing and exits 0 clean, 1 violations, 2 usage or I/O. `--index` reads the
  staged tree instead of the worktree; `--root`, `--out`, and `--publish-out`
  set the invocation and projection roots. The envelope reports `events`,
  `ledger_digest`, `last_capture_commit`, `newest_event_at`,
  `events_by_source`, `emitted_kinds`, and `omitted_kinds`; kaya evaluates no
  thresholds. `--require-kind <family.kind>`, `--require-source
  <wai|git|test-runner|model|turu>`, and `--fail-on-stale-authored` turn those
  findings into exit 1.
- Authored prose may cite ledger evidence with a
  `<!-- kaya:cites <event-id> -->` marker inside a `kaya:authored` block.
  Every cited id must exist in the ledger. When a correction supersedes a
  cited id, the block is reported stale; a human clears it with
  `kaya acknowledge <document> --block <name> --events <id>...`, which records
  one `verification.acknowledged` event and never edits authored bytes.
- Promotion is human-approved and pull-based: `promote` and `challenge`
  require `--actor`, and pending counts surface in `status`/`build` output
  instead of as prompts. Events are not conclusions.
- Every executed command prints exactly one JSON envelope to stdout; the
  envelope contract is described in [Status](docs/src/status.md).

The behavioral specification was specified by the archived openspec change
[`add-core-research-record`](openspec/changes/archive/2026-11-18-add-core-research-record/proposal.md)
(event, ledger, model, projection, promotion, adapters) and is deployed as
capability specs under [`openspec/specs/`](openspec/specs) — the document
taxonomy as
[`kaya-documents`](openspec/specs/kaya-documents/spec.md) and
[`kaya-publications`](openspec/specs/kaya-publications/spec.md) — see
[Documentation taxonomy](docs/src/document-taxonomy.md). `kaya-adapters` is
deployed as a capability spec
([`openspec/specs/kaya-adapters/spec.md`](openspec/specs/kaya-adapters/spec.md))
with its contracts under
[`.espectacular/kaya-adapters/`](.espectacular/kaya-adapters), bound by the
turu adapter. Remaining milestones are tracked in
beads (`bd ready` in a clone). This repository already dogfoods the compiler:
[docs/research/](docs/research/index.md) is kaya's own compiled dossier.

## FAQ

### Why not extend wai instead?
wai owns the workflow (what to do next); kaya owns the record (what happened
and what it meant). They observe each other's outputs instead of merging —
see [Sources and authority](docs/src/index.md#sources-and-authority).

### Is kaya.event/v0 stable?
No — it is a draft schema. It grows only by explicit revision, and events
carry a schema field so old ledgers stay readable.

### What if my AI provider disappears?
Nothing breaks. Interpretation is human-owned; AI only writes visibly
flagged proposals; the ledger and projections are plain JSONL and Markdown
in git.

### How do I get my data out?
It is already out. The ledger is append-only JSONL, the docs are Markdown —
both readable without kaya. There is no export step because there is no
lock-in.

### What happens when evidence changes under an interpretation?
The authored section is flagged stale (naming the changed evidence) and its
bytes are never touched — acknowledgment is a human act.

## Development

```sh
just ci        # cargo test, fmt + clippy, mdbook build, ah check, spk lint, openspec validate
just build     # cargo build
just test      # cargo test
mdbook build   # docs only (book.toml at root)
ddl status     # fleet tooling health
ddl doctor     # detailed diagnostics
```

`just ci` is the single source of truth: `.github/workflows/ci.yml` runs that
exact command, and lefthook gates the same spec checks on commit and push.

### Record gates

- `just record-verify` runs the read-only worktree check.
- `just record-check [warn|fail]` composes the verifier, release claims, built
  book links, and the lag gate; pull requests warn, main and releases fail.
- `just record-lag [warn|fail] [bound]` reports commits since
  `last_capture_commit` touching `src`, `docs`, `openspec`, and `.wai`
  (default bound 25).
- `just links` builds the book and fails on unresolved relative links;
  `just release-claims` checks that `docs/src/status.md` agrees with
  `Cargo.toml`.
- `just record-capture` observes the wai tree and recent commits, then rebuilds
  the products; the nightly Record workflow commits the snapshot on main and
  skips its own `chore(record):` commits.

## Docs / status / license

- [Motivation & design](docs/src/index.md)
- [Status](docs/src/status.md)
- [Releasing](RELEASING.md)
- Apache-2.0 — see [LICENSE](LICENSE)
