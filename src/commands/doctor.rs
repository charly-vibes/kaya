//! The `kaya doctor` subcommand: run the fleet-standard checks read-only and
//! emit the report envelope.
//!
//! Responsibilities: the command body only — the checks, the runner, and the
//! dashboard bridge live in the library so fleet tools can register them
//! (`kaya::doctor`).
//!
//! Rationale: the CLI owns the envelope emission and the exit contract
//! (failures only, never check's exit); the library owns what the checks
//! are.

use kaya::doctor::{NOT_APPLICABLE, kaya_doctor_runner};
use kaya::envelope::Envelope;

use genesis::doctor::CheckStatus;

/// The `kaya doctor` command: run the checks read-only and emit the report
/// envelope. Exit per the doctor contract (failures only), never check's.
pub(crate) fn cmd_doctor(fix: bool) -> Result<(Envelope, u8), (String, String)> {
    let report = kaya_doctor_runner()
        .run(std::path::Path::new("."), fix)
        .map_err(|error| ("doctor-runner".to_owned(), error.to_string()))?;
    // The doctor contract is genesis's own: exit 1 iff the summary has
    // failures, never check's exit.
    let code = report.exit_code().clamp(0, u8::MAX as i32) as u8;
    Ok((doctor_envelope(&report), code))
}

/// The envelope payload: genesis's report in kaya's wire shape, with the
/// battery's honesty rule surfaced as `not-applicable`.
fn doctor_envelope(report: &genesis::doctor::DoctorReport) -> Envelope {
    let checks: Vec<serde_json::Value> = report
        .checks
        .iter()
        .map(|entry| {
            let status = match entry.status {
                CheckStatus::Pass => "pass",
                CheckStatus::Warn | CheckStatus::Fail => {
                    if entry.message.starts_with("not applicable") {
                        NOT_APPLICABLE
                    } else if matches!(entry.status, CheckStatus::Fail) {
                        "fail"
                    } else {
                        "warn"
                    }
                }
            };
            serde_json::json!({
                "name": entry.name,
                "status": status,
                "detail": entry.message,
            })
        })
        .collect();
    Envelope::ok(
        "doctor",
        serde_json::json!({
            "tool": report.tool,
            "checks": checks,
            "summary": {
                "pass": report.checks.iter().filter(|c| c.status == CheckStatus::Pass).count(),
                "warn": report.checks.iter().filter(|c| c.status == CheckStatus::Warn).count(),
                "fail": report.checks.iter().filter(|c| c.status == CheckStatus::Fail).count(),
            },
        }),
    )
}
