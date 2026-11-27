---
tags: [pipeline-run:tdd-ro5u-2026-11-27-add-update-check-release-aware-update-notice, pipeline-step:plan]
---

PLAN add-update-check: (1) RED — new tests/update_check.rs with three tests: stdout byte-identity (CI=1 vs seeded 999.0.0 cache, env_remove of all CI vars), stderr notice line names 999.0.0, KAYA_UPDATE_CHECK=0 suppresses stderr. Seed <tmp>/genesis/update-check/kaya-vibes.json {checked_at:now, latest:'999.0.0', published_at:null, ttl_secs:604800}; XDG_CACHE_HOME pointed at tmp. (2) GREEN — Cargo.toml features=[update-check]; main.rs hook between maybe_print_version_json and Cli::try_parse: KAYA_UPDATE_CHECK=0 opt-out, else genesis::update_check::check('kaya-vibes', CARGO_PKG_VERSION) + eprintln notice. (3) full cargo test, ah check --run-tests, strict validate.
