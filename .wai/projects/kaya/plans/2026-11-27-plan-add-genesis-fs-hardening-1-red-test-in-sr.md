---
tags: [pipeline-run:tdd-ro5u-2026-11-27-add-genesis-fs-hardening-atomic-collision-free-publication-writes, pipeline-step:plan]
---

PLAN add-genesis-fs-hardening: (1) RED: test in src/publication (unit) + integration — assert genesis::fs::staging_path_for(target) != target.tmp; assert a kaya build into a tempdir leaves no *.tmp siblings; assert pages byte-identical (existing suites already pin bytes). (2) GREEN: write_atomic body → genesis::fs::atomic_write(path, bytes).map_err(map fs error onto PublicationError::io(LABEL_IO,'write',...)); keep signature. (3) Delete dead staging code; full cargo test; spec delta scenarios (concurrent_builds, swapped_link, shape_unchanged) covered by staging-path tests + existing suites.
