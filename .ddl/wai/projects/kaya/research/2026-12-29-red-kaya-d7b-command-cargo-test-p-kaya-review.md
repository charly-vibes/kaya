---
tags: [pipeline-run:tdd-ro5u-2026-12-29-kaya-d7b-fixes-divergence, pipeline-step:red]
---

RED kaya-d7b: command='cargo test -p kaya-review' result: 7/7 suggestion tests fail (empty suggestions / divergence None); shipped suites green (checks 10, hierarchy 8, analysis 6, language 5). RED added ReviewReport.divergence: Option<DivergenceNote> (report-shape plumbing per MODIFIED requirement, divergence: None at RED). GREEN corrections to the skeleton docs: divergence signature must take document_grade (the SHIPPED whole-prose report grade per the scoped rollup ruling — NOT a paragraph-count sum; skeleton doc comment says otherwise, fix in GREEN): divergence(document_grade: u64, paragraph_reports) -> Option<DivergenceNote>; review computes it after grade. Suggestion class = sentence grade >= 10 at sentences=1 regardless of the 14-word tier guard.
