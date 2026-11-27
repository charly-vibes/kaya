# Tasks: add-genesis-fs-hardening

## 1. Red

- [x] 1.1 Add a red test proving the staging path is not `<target>.tmp`,
      by construction rather than by racing: assert genesis's
      `staging_path_for(target)` never yields `<target>.tmp`, and that a
      `kaya build` leaves no `<target>.tmp` sibling behind after writing
      its pages
- [x] 1.2 Add a test that a symlink at the staging path does not redirect the
      staged write (requires the staging name to be observable or injectable)

## 2. Green

- [x] 2.1 Swap `src/publication/io.rs::write_atomic` to
      `genesis::fs` staging + rename behind the existing
      `PublicationError::io` mapping
- [x] 2.2 Delete the dead local staging code; keep `read_text`/`read_bytes`
      untouched
- [x] 2.3 `cargo test` full suite green, kaya-publications scenarios
      unmodified

## 3. Verify

- [x] 3.1 `ah check --run-tests` and `openspec validate --strict`
- [x] 3.2 `cargo clippy --all-targets` clean; pretender gate considered
