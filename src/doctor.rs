//! The fleet-standard doctor over kaya's domain health: the `DoctorCheck`
//! implementations other tools register into their dashboard via
//! [`register_status_bridge`], plus the runner assembly.
//!
//! Responsibilities: the ledger-integrity check behind the shared streaming
//! pass, the authored-block staleness check behind `kaya check`'s staleness
//! pass, the standard battery's checks (each honest when unconfigured), the
//! runner, and the `genesis::status` dashboard bridge.
//!
//! Rationale: kaya's domain-health work already exists at higher fidelity —
//! the doctor wraps it, never re-derives it, and mutates nothing: the
//! kaya-verification capability requires verification to create, modify,
//! and delete nothing, so no domain check is auto-fixable.

use std::path::Path;

use genesis::doctor::{DoctorCheck, DoctorRunner};
use genesis::suite_linter::{LintResult, Severity};

use crate::ledger;
use crate::verification;

/// Status string for an entry whose finding is the battery's honesty rule:
/// the check is wired but not configured here.
pub const NOT_APPLICABLE: &str = "not-applicable";

// ---------------------------------------------------------------------------
// Domain checks
// ---------------------------------------------------------------------------

/// Ledger integrity: one streaming pass over the default ledger, behind
/// `kaya status`. A missing ledger is a failing finding naming `kaya init`
/// — a broken precondition, not an absent feature.
pub struct LedgerIntegrityCheck;

impl DoctorCheck for LedgerIntegrityCheck {
    fn name(&self) -> &'static str {
        "ledger-integrity"
    }

    fn description(&self) -> &'static str {
        "Verify the ledger is readable, newline-terminated, and digest-stable"
    }

    fn run(&self, root: &Path) -> Result<Vec<LintResult>, Box<dyn std::error::Error>> {
        match ledger::shape_at(&root.join(ledger::LEDGER_PATH)) {
            Ok(shape) if shape.replay_integrity == "ok" => Ok(vec![]),
            Ok(shape) => Ok(vec![LintResult::new(
                format!(
                    "the ledger's tail is not newline-terminated ({}): run `kaya import --repair` or rewrite the final line",
                    shape.replay_integrity
                ),
                Severity::Warning,
            )]),
            Err(err) => Ok(vec![LintResult::new(err.to_string(), Severity::Error)]),
        }
    }
}

/// Authored-block staleness: the staleness pass behind `kaya check`,
/// read-only over the worktree. Findings are warnings, not failures: the
/// human owns staleness (`kaya check --fail-on-stale-authored` is opt-in),
/// and the doctor must not inherit check's exit contract.
pub struct AuthoredBlockStalenessCheck;

impl DoctorCheck for AuthoredBlockStalenessCheck {
    fn name(&self) -> &'static str {
        "authored-block-staleness"
    }

    fn description(&self) -> &'static str {
        "Detect authored blocks whose cited evidence changed since the last re-author"
    }

    fn run(&self, root: &Path) -> Result<Vec<LintResult>, Box<dyn std::error::Error>> {
        let options = verification::CheckOptions {
            index: false,
            ..Default::default()
        };
        match verification::check(
            root,
            Path::new("docs/research"),
            Path::new("docs/public"),
            None,
            &options,
        ) {
            Ok(outcome) => Ok(outcome
                .stale
                .iter()
                .map(|stale| {
                    LintResult::new(
                        format!(
                            "{}: block {} cites changed evidence {:?} — re-author or `kaya acknowledge`",
                            stale.path,
                            stale.block,
                            stale.evidence
                        ),
                        Severity::Warning,
                    )
                })
                .collect()),
            Err(error) => Ok(vec![LintResult::new(
                format!("{}: {}", error.label, error.message),
                Severity::Warning,
            )]),
        }
    }
}

// ---------------------------------------------------------------------------
// Standard battery (wired, not skipped; each n/a-honest when unconfigured)
// ---------------------------------------------------------------------------

/// In a git repository? The battery's plain precondition check.
pub struct InGitRepoCheck;

impl DoctorCheck for InGitRepoCheck {
    fn name(&self) -> &'static str {
        "in-git-repo"
    }

    fn description(&self) -> &'static str {
        "Verify the working directory is inside a git repository"
    }

    fn run(&self, _root: &Path) -> Result<Vec<LintResult>, Box<dyn std::error::Error>> {
        match genesis::git::repo_root() {
            Ok(_) => Ok(vec![]),
            Err(_) => Ok(vec![not_applicable_result(
                "not a git repository: the check has nothing to verify here",
            )]),
        }
    }
}

/// A kaya config file? None exists today, so the check is wired and always
/// reports not-applicable — never healthy.
pub struct ConfigCheck;

impl DoctorCheck for ConfigCheck {
    fn name(&self) -> &'static str {
        "config"
    }

    fn description(&self) -> &'static str {
        "Verify the tool's config file parses and names valid keys"
    }

    /// No config file exists today, so the check is wired and always
    /// reports not-applicable — never healthy (genesis 0.17 hook).
    fn not_applicable(&self) -> Option<String> {
        Some(
            "kaya has no config file today: publication and verification options are CLI flags"
                .into(),
        )
    }

    fn run(&self, _root: &Path) -> Result<Vec<LintResult>, Box<dyn std::error::Error>> {
        Ok(vec![])
    }
}

/// A CI workflow directory? The battery's check over `.github/workflows/`.
pub struct CiWorkflowCheck;

impl DoctorCheck for CiWorkflowCheck {
    fn name(&self) -> &'static str {
        "ci-workflow"
    }

    fn description(&self) -> &'static str {
        "Verify the repository's CI workflow files are present and parseable"
    }

    fn run(&self, root: &Path) -> Result<Vec<LintResult>, Box<dyn std::error::Error>> {
        let workflows = root.join(".github/workflows");
        if !workflows.is_dir() {
            return Ok(vec![not_applicable_result(
                "no .github/workflows directory: nothing to verify here",
            )]);
        }
        let count = std::fs::read_dir(&workflows)?
            .filter_map(|entry| entry.ok())
            .filter(|entry| {
                entry
                    .path()
                    .extension()
                    .is_some_and(|e| e == "yml" || e == "yaml")
            })
            .count();
        if count == 0 {
            return Ok(vec![LintResult::new(
                ".github/workflows exists but holds no workflow file",
                Severity::Warning,
            )]);
        }
        Ok(vec![])
    }
}

/// Managed-block vocabulary? Publication owns it and enforces block state at
/// every build; the generic check would lie by omission, so it is wired and
/// always not-applicable.
pub struct ManagedBlocksCheck;

impl DoctorCheck for ManagedBlocksCheck {
    fn name(&self) -> &'static str {
        "managed-blocks"
    }

    fn description(&self) -> &'static str {
        "Verify configured managed blocks match their generated content"
    }

    /// kaya's managed-block state is publication's own vocabulary, enforced
    /// at build time — wired and always not-applicable (genesis 0.17 hook).
    fn not_applicable(&self) -> Option<String> {
        Some(
            "kaya's managed-block state is publication's own vocabulary, enforced at build time"
                .into(),
        )
    }

    fn run(&self, _root: &Path) -> Result<Vec<LintResult>, Box<dyn std::error::Error>> {
        Ok(vec![])
    }
}

/// The honesty rule's result: the check ran, is wired, and is unconfigured.
fn not_applicable_result(reason: impl Into<String>) -> LintResult {
    LintResult::new(
        format!("{}: {}", NOT_APPLICABLE.replace('-', " "), reason.into()),
        Severity::Advisory,
    )
}

// ---------------------------------------------------------------------------
// Runner, envelope, dashboard bridge
// ---------------------------------------------------------------------------

/// Every kaya doctor check, in report order.
pub fn kaya_doctor_runner() -> DoctorRunner {
    DoctorRunner::new(vec![
        Box::new(LedgerIntegrityCheck),
        Box::new(AuthoredBlockStalenessCheck),
        Box::new(InGitRepoCheck),
        Box::new(ConfigCheck),
        Box::new(CiWorkflowCheck),
        Box::new(ManagedBlocksCheck),
    ])
    .with_tool_name("kaya")
}

/// Register kaya's doctor with a fleet `status` dashboard builder.
///
/// The bridge exposes the doctor summary through
/// `genesis::status::StatusBuilder::register_doctor`; fleet tools call this
/// when building their multi-tool status report.
pub fn register_status_bridge(builder: &mut genesis::status::StatusBuilder) {
    builder.register_doctor("kaya", kaya_doctor_runner());
}
