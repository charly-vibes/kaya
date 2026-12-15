---
tags: [pipeline-run:tdd-ro5u-2026-11-27-add-genesis-fs-hardening-atomic-collision-free-publication-writes, pipeline-step:ship-close]
---

SHIP-CLOSE add-genesis-fs-hardening: shipped — write_atomic delegates to genesis::fs::atomic_write (unique sibling staging, no-follow open, bounded Windows retry); FsError→PublicationError mapping; red-then-green sentinel unit test. Human approval received. No push.
