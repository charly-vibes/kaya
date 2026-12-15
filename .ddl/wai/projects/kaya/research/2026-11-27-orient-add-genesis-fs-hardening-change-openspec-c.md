---
tags: [pipeline-run:tdd-ro5u-2026-11-27-add-genesis-fs-hardening-atomic-collision-free-publication-writes, pipeline-step:orient]
---

ORIENT add-genesis-fs-hardening: change openspec/changes/add-genesis-fs-hardening — swap src/publication/io.rs write_atomic (fixed '<target>.tmp' staging, lines 40-56) to genesis::fs atomic_write (staging_path_for unique sibling + open_staging_no_follow + with_sharing_retry; FsError type). Callers: build.rs:90,97,113 via use super::io::{read_bytes, read_text, write_atomic} — signature Result<(), PublicationError> preserved, errors map onto PublicationError::io/LABEL_IO. Acceptance: no <target>.tmp staging (staging_path_for never yields it; build leaves no .tmp sibling), no-follow staging, byte-identical pages, kaya-publications scenarios unmodified.
