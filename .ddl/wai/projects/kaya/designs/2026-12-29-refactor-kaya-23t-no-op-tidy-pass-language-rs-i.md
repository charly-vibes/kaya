---
tags: [pipeline-run:tdd-ro5u-2026-12-29-kaya-23t-kaya-review-language-profiles, pipeline-step:refactor]
---

REFACTOR kaya-23t: no-op tidy pass — language.rs is a single ~100-line impl written to the pinned spec surface minutes ago: no duplication (one enum, one error variant), names are the spec's own vocabulary (Language/detect/from_code/UnsupportedLanguage/unsupported-language), no boundary to clarify beyond the existing lib.rs re-export. Tests stayed green through the fmt pass (4/4). Behavior expansion and unrelated cleanup are forbidden by this step; nothing qualifies. Tidy commit: none needed — feature commit only.
