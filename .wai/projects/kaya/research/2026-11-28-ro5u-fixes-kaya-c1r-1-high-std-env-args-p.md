---
tags: [pipeline-run:tdd-ro5u-2026-11-28-kaya-c1r-scratch-error-recording-for-feedback-from-last-error, pipeline-step:fix-review]
---

RO5U-FIXES kaya-c1r: (1) HIGH — std::env::args() panics on non-UTF-8 argv; record_error_scratch runs inside the error path, so a recording-triggered crash would shadow the real error. Switched to std::env::args_os() with to_string_lossy (src/main.rs:613). (2) MEDIUM — pre-existing feedback_from_last_error_without_record_errors went environment-dependent the moment recording landed: it read the developer's real ~/.cache/kaya/errors.jsonl written by earlier failing invocations in the same suite run. Made the cli suite hermetic by pinning XDG_CACHE_HOME to the workdir in tests/common kaya_dir; tests/status_build_properties.rs (asserts nothing written inside the workspace) overrides the pin to a temp cache outside the workspace. Full suite rerun after fixes: 261 passed, 0 failed; clippy --all-targets clean; fmt clean.
