# Tasks: add-review-command

Red→green per kaya-ac3; each scenario below is a contract-test shape bound
in `.espectacular`. The worktree holds a single-language draft (red
`tests/review.rs`, analysis helpers in `src/commands/review.rs`) — task 1
reconciles it against the approved spec, including the crate split.

Tickets: kaya-23t (perfiles de lenguaje), kaya-ju5 (núcleo de análisis),
kaya-h9g (CLI/wrapper), kaya-c09 (wasm gate), kaya-5q5 (bindings/PR).

## 1. Red — the crate and its failing tests (kaya-ac3)

- [x] 1.1 Create the `kaya-review` crate (workspace member, lib only,
      **zero dependencies**): `Language` (English, Spanish) with profiles
      (stopword sets, display code), `Language::detect` (stopword
      scoring, tie/signal-less → English), `unsupported-language`
      refusal for unknown codes, and the pure analysis surface
      (`review(&str, Language) -> ReviewReport`, `strip_markdown`,
      `split_sentences`, `ari`, `rank`, `flagged_sentences`).
- [x] 1.2 Crate unit tests (red first): the layer's scenario shapes —
      exact metrics on `plain_thirteen_word_document`, tier counts on
      `tiered_letter_density_sentences` + the unflagged
      `ten_word_fourteen_letter_sentence`, prose-only counting on
      `document_with_code_and_links`, grade clamp on
      `short_common_words_document`, Spanish accents + `¡¿` on
      `spanish_accents_document`, detection on
      `stopword_contrasted_documents` + override on
      `spanish_document_forced_en`, refusal on `foreign_language_code`.
- [x] 1.3 `tests/review.rs` reconciled to the spec: envelope carries
      `language`; `--language en` overrides detection; absence refuses
      `missing-document` (exit 1, path named). `cargo test --test review`
      fails for the missing wiring, not setup breakage.

## 2. Green — wire the wrapper (kaya-ac3)

- [x] 2.1 `Cargo.toml`: workspace table + `kaya-review` path dependency.
- [x] 2.2 `Review { document, language }` clap variant in `src/main.rs`
      (value enum `auto|en|es`, default auto) with its dispatch arm;
      module line in `src/commands/mod.rs`.
- [x] 2.3 `src/commands/review.rs` reduced to the wrapper: file read
      (`missing-document` / `document-io`), core call, envelope mapping —
      no analysis logic left behind.
- [x] 2.4 Crate tests, `cargo test --test review`, then the full suite
      (`cargo test`) green and regression-clean.

## 3. Wasm gate (kaya-ac3)

- [x] 3.1 `just wasm-check`: `cargo check -p kaya-review --target
      wasm32-unknown-unknown` — succeeds with no feature toggles or cfg
      stubs.
- [x] 3.2 `wasm-check` wired into `just ci` so the portability gate runs
      in CI, not only locally.

## 4. Bindings, docs, ship (kaya-ac3)

- [ ] 4.1 `.espectacular` bindings: change overlay plus
      `.espectacular/kaya-review/*.toml` — one runner per scenario
      (`[tests] cargo = [{flags = "<test name>"}]`).
- [ ] 4.2 README: command list gains `kaya review` with its
      `--language` flag; a line noting the `kaya-review` crate is
      wasm-portable. CHANGELOG entry under Unreleased.
- [ ] 4.3 `ah check --changes add-review-command` correspondence green;
      `just lint && just test` green; PR.
