---
tags: [pipeline-run:tdd-ro5u-2026-11-27-add-doctor-dashboard-bridge-doctor-dashboard-projection, pipeline-step:red]
---

RED add-doctor-dashboard-bridge: tests/doctor.rs with doctor_reports_healthy_ledger_and_staleness_on_a_clean_repo (pass+pass+config n/a), doctor_failure_beats_stale_exit_doctor_contract_not_check_exit (exit 0 with a fail entry, or exit 1 only per doctor summary — NOT check's exit 1 semantics; pin: exit code = 1 iff summary.fail>0), doctor_is_read_only (snapshot tree incl .kaya before/after byte-equal), doctor_envelope_shape (one JSON object, kind 'doctor'). Pre-change all fail: no kaya doctor subcommand exists (unknown-command error envelope).
