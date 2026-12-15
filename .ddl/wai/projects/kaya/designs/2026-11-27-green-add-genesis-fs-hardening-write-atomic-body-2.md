---
tags: [pipeline-run:tdd-ro5u-2026-11-27-add-genesis-fs-hardening-atomic-collision-free-publication-writes, pipeline-step:green]
---

GREEN add-genesis-fs-hardening: write_atomic body → genesis::fs::atomic_write; FsError mapped (Io → PublicationError::io, other variants → PublicationError::new(LABEL_IO)); module docs updated; unused PathBuf import dropped. Red test staging_never_uses_the_fixed_tmp_sibling now green; cargo test full 36/36 suites 0 failures.
