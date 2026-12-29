---
tags: [pipeline-run:tdd-ro5u-2026-12-29-kaya-h9g-kaya-review-cli-wrapper, pipeline-step:green]
---

REFACTOR kaya-h9g: no-op tidy — the wrapper is 60 lines of IO + match + json mapping; ReviewLanguage lives beside the Command enum it serves; no duplication left (the entire analysis block moved out, nothing re-exported twice). Tests green through fmt. No tidy commit.
