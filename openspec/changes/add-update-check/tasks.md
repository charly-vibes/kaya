# Tasks: add-update-check

## 1. Red

- [ ] 1.0 Locate the cache redirection for tests: genesis resolves the
      cache root via `XDG_CACHE_HOME` (genesis/src/update_check.rs:75-77),
      so tests point it at a tempdir and seed
      `<tmp>/genesis/update-check/kaya-vibes.json`; confirm no other
      cache-root knob exists before relying on it
- [ ] 1.1 Test: stdout byte-identity — run a command with the check disabled
      (`CI=1`) and with a seeded cache claiming a newer version; assert the
      stdout envelope bytes are equal
- [ ] 1.2 Test: with a seeded newer-version cache and no CI env, one stderr
      line names the newer version
- [ ] 1.3 Test: `KAYA_UPDATE_CHECK=0` suppresses the notification

## 2. Green

- [ ] 2.1 Enable `update-check` on the `genesis-vibes` dependency
- [ ] 2.2 Hook `genesis::update_check::check("kaya-vibes", …)` into `main`
      after the version-json pre-parse, before `Cli::parse`; stderr line on
      newer release; `KAYA_UPDATE_CHECK=0` opt-out

## 3. Verify

- [ ] 3.1 Full `cargo test` green; `ah check --run-tests`;
      `openspec validate --strict`; clippy clean
