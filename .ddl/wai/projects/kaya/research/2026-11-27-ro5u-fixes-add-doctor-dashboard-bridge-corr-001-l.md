---
tags: [pipeline-run:tdd-ro5u-2026-11-27-add-doctor-dashboard-bridge-doctor-dashboard-projection, pipeline-step:fix-review]
---

RO5U-FIXES add-doctor-dashboard-bridge: CORR-001 ledger::shape_at(&Path) added (shape() delegates to shape_at(LEDGER_PATH)); LedgerIntegrityCheck now honors root via shape_at(root.join(LEDGER_PATH)) — dashboard bridge works against the caller's tree. CORR-002 dead ShapeError::NotARegularLedger dropped; variants carry their path (MissingLedger(PathBuf), Io{path,source}) so messages name the tree actually read; status.rs maps two variants to the same labels. CORR-003 doctor exit code now genesis's own DoctorReport::exit_code() contract instead of a re-derived fail scan. CORR-004 kaya::doctor::NOT_APPLICABLE pub, bin envelope imports it. CLAR-001 ledger check description reworded to 'readable, newline-terminated, digest-stable'. Verification: cargo test all suites 0 failed; clippy clean; ah check 0 issues.
