---
tags: [pipeline-run:tdd-ro5u-2026-12-29-kaya-h9g-kaya-review-cli-wrapper, pipeline-step:refactor]
---

REFACTOR kaya-h9g (retagged; prior add landed while the run pointer read green): no-op tidy — wrapper is ~60 lines of IO + resolution match + envelope mapping; ReviewLanguage sits beside the Command enum it serves; no duplication (analysis block fully moved to the crate). Tests green through fmt (6/6). No tidy commit.
