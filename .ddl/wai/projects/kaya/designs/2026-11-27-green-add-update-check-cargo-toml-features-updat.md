---
tags: [pipeline-run:tdd-ro5u-2026-11-27-add-update-check-release-aware-update-notice, pipeline-step:green]
---

GREEN add-update-check: Cargo.toml features=[update-check] on genesis-vibes; main.rs hook between maybe_print_version_json and Cli::try_parse — KAYA_UPDATE_CHECK=0 opt-out, genesis::update_check::check('kaya-vibes', CARGO_PKG_VERSION), eprintln notice. tests/update_check.rs 4/4 (notice line, stdout byte-identity, opt-out, current-version silence). Full cargo test 37/37 suites, clippy clean.
