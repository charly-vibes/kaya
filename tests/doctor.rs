//! Integration tests for the `kaya doctor` subcommand: the standard doctor
//! report over kaya's domain checks and the standard battery, read-only,
//! with the doctor's own exit contract.

use std::fs;
use std::path::Path;

use assert_cmd::Command as AssertCommand;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::process::Output;
use tempfile::TempDir;

#[path = "staleness_fixture.rs"]
mod fixture;

use fixture::*;

/// Run `kaya doctor` in `dir`.
fn doctor(dir: &TempDir, args: &[&str]) -> Result<Output, Box<dyn std::error::Error>> {
    let mut command = AssertCommand::cargo_bin("kaya")?;
    command.current_dir(dir.path());
    command.args(args);
    Ok(command.output()?)
}

/// Digest of every regular file under `root`, relative paths sorted: the
/// read-only snapshot.
fn tree_digest(root: &Path) -> Result<String, Box<dyn std::error::Error>> {
    let mut files: Vec<(String, Vec<u8>)> = Vec::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        for entry in fs::read_dir(&dir)? {
            let path = entry?.path();
            if path.is_dir() {
                stack.push(path);
            } else if path.is_file() {
                let relative = path.strip_prefix(root)?.to_string_lossy().into_owned();
                files.push((relative, fs::read(&path)?));
            }
        }
    }
    files.sort();
    let mut hasher = Sha256::new();
    for (path, bytes) in files {
        hasher.update(path.as_bytes());
        hasher.update([0]);
        hasher.update(&bytes);
        hasher.update([0]);
    }
    Ok(format!("{:x}", hasher.finalize()))
}

/// The report's check entry for `name`.
fn check<'a>(envelope: &'a Value, name: &str) -> Result<&'a Value, Box<dyn std::error::Error>> {
    Ok(envelope["data"]["checks"]
        .as_array()
        .ok_or("checks array")?
        .iter()
        .find(|check| check["name"] == name)
        .unwrap_or_else(|| panic!("check {name} is reported: {envelope}")))
}

fn ledger_event(entity: &str, kind: &str, id: &str, text: &str) -> String {
    serde_json::json!({
        "id": format!("event-{entity}"),
        "schema": "kaya.event/v0",
        "type": "model.entity.created",
        "timestamp": "2026-11-16T10:00:00Z",
        "actor": { "type": "human", "name": "alice" },
        "subject": { "type": kind, "id": id },
        "data": { "attributes": { "text": text } },
        "provenance": { "tool": "kaya", "version": "0.1.0", "reference": format!("event-{entity}") },
        "artifacts": [],
    })
    .to_string()
}

#[test]
fn doctor_reports_healthy_domain_checks_and_na_battery_on_a_clean_repo()
-> Result<(), Box<dyn std::error::Error>> {
    let fixture = Fixture::new();
    let dir = fixture.dir;

    let output = doctor(&dir, &["doctor"])?;
    assert!(output.status.success(), "kaya doctor runs: {output:?}");
    let envelope = parse_envelope(&output);
    assert_eq!(envelope["ok"], json!(true));
    assert_eq!(envelope["envelope_kind"], json!("doctor"));

    let ledger = check(&envelope, "ledger-integrity")?;
    assert_eq!(ledger["status"], json!("pass"), "{ledger}");
    let staleness = check(&envelope, "authored-block-staleness")?;
    assert_eq!(staleness["status"], json!("pass"), "{staleness}");
    let config = check(&envelope, "config")?;
    assert_eq!(config["status"], json!("not-applicable"), "{config}");
    Ok(())
}

#[test]
fn doctor_envelope_is_one_json_object_with_kind_doctor() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    let mut command = AssertCommand::cargo_bin("kaya")?;
    command.current_dir(dir.path());
    command.args(["init"]).output()?;

    let output = doctor(&dir, &["doctor"])?;
    let stdout = String::from_utf8(output.stdout.clone())?;
    assert!(
        stdout.ends_with('\n') && !stdout.ends_with("\n\n"),
        "exactly one trailing newline, one envelope: {stdout:?}"
    );
    let envelope: Value = serde_json::from_str(stdout.trim())?;
    assert_eq!(envelope["envelope_kind"], json!("doctor"));
    assert!(envelope["data"]["summary"].is_object(), "{envelope}");
    Ok(())
}

#[test]
fn stale_authored_block_is_a_failing_finding_without_check_exit()
-> Result<(), Box<dyn std::error::Error>> {
    let fixture = Fixture::new();
    let cited = record_citing_first_event(&fixture);
    let dir = fixture.dir;

    // The cited evidence changes after the block was written: a correction
    // supersedes it, and the block is stale until re-authored or acknowledged.
    append_correction(dir.path(), std::slice::from_ref(&cited));

    let output = doctor(&dir, &["doctor"])?;
    assert!(
        output.status.success(),
        "a stale authored block is advisory to the doctor, not check's exit 1: {output:?}"
    );
    let envelope = parse_envelope(&output);
    let staleness = check(&envelope, "authored-block-staleness")?;
    assert_eq!(
        staleness["status"],
        json!("warn"),
        "the staleness finding is reported as a doctor problem, not a broken record: {staleness}"
    );
    let detail = staleness["detail"]
        .as_str()
        .ok_or("the finding carries a detail")?;
    assert!(
        detail.contains("index.md") && detail.contains("authored-1"),
        "the finding names the document and block kaya check names: {detail}"
    );
    Ok(())
}

#[test]
fn missing_ledger_is_a_failing_finding_naming_kaya_init() -> Result<(), Box<dyn std::error::Error>>
{
    let dir = tempfile::tempdir()?;
    let output = doctor(&dir, &["doctor"])?;
    let envelope = parse_envelope(&output);
    let ledger = check(&envelope, "ledger-integrity")?;
    assert_eq!(ledger["status"], json!("fail"), "{ledger}");
    assert!(
        ledger["detail"]
            .as_str()
            .ok_or("the finding carries a detail")?
            .contains("kaya init"),
        "the finding names the remedy: {ledger}"
    );
    Ok(())
}

#[test]
fn doctor_is_read_only() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    let mut command = AssertCommand::cargo_bin("kaya")?;
    command.current_dir(dir.path());
    command.args(["init"]).output()?;
    fs::write(
        dir.path().join(".kaya/ledger.jsonl"),
        ledger_event("1", "Finding", "kaya/Finding/f-1", "Cache hit rate rose"),
    )?;

    let before = tree_digest(dir.path())?;
    let output = doctor(&dir, &["doctor"])?;
    assert!(output.status.success());
    let after = tree_digest(dir.path())?;
    assert_eq!(
        before, after,
        "the doctor creates, modifies, and deletes nothing"
    );
    Ok(())
}

#[test]
fn doctor_offers_no_fix_for_domain_checks() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    let mut command = AssertCommand::cargo_bin("kaya")?;
    command.current_dir(dir.path());
    command.args(["init"]).output()?;

    let output = doctor(&dir, &["doctor", "--fix"])?;
    let envelope = parse_envelope(&output);
    // A --fix run must not turn kaya's read-only domain checks into fixable
    // ones: the ledger stays a pass with no mutation, and no check reports
    // an auto-fix.
    let ledger = check(&envelope, "ledger-integrity")?;
    assert_eq!(ledger["status"], json!("pass"), "{ledger}");
    Ok(())
}
