# Tasks: add-review-command

Red→green per kaya-ac3; each scenario below is a contract-test shape bound
in `.espectacular`. The worktree already holds a red `tests/review.rs`
draft — task 1 reconciles it against the approved spec, task 2 makes it
green, task 3 binds and ships.

## 1. Red — failing tests first (kaya-ac3)

- [ ] 1.1 Reconcile the drafted `tests/review.rs` with the spec: four
      contract tests — `review_ranks_a_clear_document` (exact metrics,
      grade 3, rank clear), `review_flags_hard_and_very_hard_sentences`
      (separate tiers, guard on the 10-word letter-heavy sentence),
      `review_ignores_markdown_code_and_links` (prose-only counting),
      `review_without_file_is_a_labeled_error` (`missing-document`,
      exit 1, path named). Extract the fixture builders the layer names
      (`plain_thirteen_word_document`,
      `tiered_letter_density_sentences`, `document_with_code_and_links`,
      `absent_document_path`).
- [ ] 1.2 `cargo test --test review` — confirm all four fail for the
      missing behavior (unknown subcommand), not setup breakage.

## 2. Green — minimum production change (kaya-ac3)

- [ ] 2.1 `Review { document }` clap variant in `src/main.rs` with its
      dispatch arm; module line in `src/commands/mod.rs`.
- [ ] 2.2 `src/commands/review.rs`: read + labeled failures
      (`missing-document` / `document-io`), `strip_markdown`,
      `split_sentences`, `ari` (clamped, div-by-zero-safe), `rank`
      bands, `flagged_sentences` with the 14-word guard, envelope data
      exactly as the spec requires.
- [ ] 2.3 `cargo test --test review` green; then the full suite
      (`cargo test`) regression-clean.

## 3. Bindings, docs, ship (kaya-ac3)

- [ ] 3.1 `.espectacular` bindings: change overlay plus
      `.espectacular/kaya-review/*.toml` — one runner per scenario
      (`[tests] cargo = [{flags = "<test name>"}]`).
- [ ] 3.2 README command list gains the `kaya review` line; CHANGELOG
      entry under Unreleased.
- [ ] 3.3 `ah check --changes add-review-command` correspondence green;
      `just lint && just test` green; PR.
