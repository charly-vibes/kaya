---
tags: [pipeline-run:tdd-ro5u-2026-11-27-add-update-check-release-aware-update-notice, pipeline-step:orient]
---

ORIENT add-update-check: genesis::update_check contract verified in source — check(crate,current) skips on CI/TF_BUILD/GITHUB_ACTIONS/GITLAB_CI/GENESIS_NO_UPDATE_CHECK non-empty (update_check.rs:110-129); cache at XDG_CACHE_HOME/genesis/update-check/<crate>.json (cache path update_check.rs:75-88); fresh cache hit = checked_at within ttl_secs (fetch.rs:28); notice() formats 'crate X available — you have Y (cargo install crate)'; stderr-only by contract. kaya main.rs:347 pre-parse then Cli::try_parse — hook goes between. Seeded entry shape: {checked_at, latest, published_at, ttl_secs} (cache.rs:4-9). Tests must env_remove CI vars (runner may be CI). Tasks 1.0-3.1 confirmed actionable.
