//! Integration tests for the MVP-1 CLI skeleton: the init/status envelopes.

use assert_cmd::Command;
use serde_json::{Value, json};
use std::fs;
use std::path::Path;

mod common;

use common::{assert_success_envelope, kaya, parse_envelope, sha256_hex};

const LEDGER: &str = ".kaya/ledger.jsonl";
const EMPTY_SHA256: &str = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";

#[test]
fn init_creates_empty_ledger() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;

    let output = kaya(&dir).arg("init").output()?;
    assert!(
        output.status.success(),
        "init failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    let envelope = parse_envelope(&output);
    assert_success_envelope(&envelope);
    assert_eq!(envelope["envelope_kind"], json!("init"));
    assert_eq!(envelope["data"]["ledger"], json!(LEDGER));
    assert_eq!(envelope["data"]["created"], json!(true));

    let ledger_path = dir.path().join(LEDGER);
    assert!(ledger_path.is_file(), "init must create {LEDGER}");
    assert!(
        fs::read(&ledger_path)?.is_empty(),
        "init must create an empty ledger"
    );
    Ok(())
}

#[test]
fn init_twice_is_idempotent_and_never_truncates() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    let ledger_path = dir.path().join(LEDGER);

    let first = kaya(&dir).arg("init").output()?;
    assert!(first.status.success());
    assert_eq!(parse_envelope(&first)["data"]["created"], json!(true));

    let stored = b"{\"id\":\"evt-1\",\"schema\":\"kaya.event/v0\"}\n";
    fs::write(&ledger_path, stored)?;

    let second = kaya(&dir).arg("init").output()?;
    assert!(
        second.status.success(),
        "second init failed: {}",
        String::from_utf8_lossy(&second.stderr)
    );

    let envelope = parse_envelope(&second);
    assert_success_envelope(&envelope);
    assert_eq!(envelope["envelope_kind"], json!("init"));
    assert_eq!(envelope["data"]["created"], json!(false));
    assert_eq!(
        fs::read(&ledger_path)?.as_slice(),
        stored.as_slice(),
        "init must leave an existing ledger byte-identical"
    );
    Ok(())
}

#[test]
fn status_reports_empty_ledger() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    assert!(kaya(&dir).arg("init").output()?.status.success());

    let output = kaya(&dir).arg("status").output()?;
    assert!(
        output.status.success(),
        "status failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    let envelope = parse_envelope(&output);
    assert_success_envelope(&envelope);
    assert_eq!(envelope["envelope_kind"], json!("status"));
    assert_eq!(envelope["data"]["ledger"], json!(LEDGER));
    assert_eq!(envelope["data"]["events"], json!(0));
    assert_eq!(envelope["data"]["bytes"], json!(0));
    assert_eq!(envelope["data"]["digest"], json!(EMPTY_SHA256));
    assert_eq!(envelope["data"]["replay_integrity"], json!("ok"));
    Ok(())
}

#[test]
fn status_counts_events_and_digests_exact_bytes() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    let ledger_path = dir.path().join(LEDGER);
    fs::create_dir_all(ledger_path.parent().ok_or("ledger path has no parent")?)?;

    let first = json!({ "id": "evt-1", "schema": "kaya.event/v0" });
    let second = json!({ "id": "evt-2", "schema": "kaya.event/v0" });
    let body = format!(
        "{}\n{}\n",
        serde_json::to_string(&first)?,
        serde_json::to_string(&second)?
    );
    fs::write(&ledger_path, &body)?;

    let output = kaya(&dir).arg("status").output()?;
    assert!(
        output.status.success(),
        "status failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    let envelope = parse_envelope(&output);
    assert_success_envelope(&envelope);
    assert_eq!(envelope["envelope_kind"], json!("status"));
    assert_eq!(envelope["data"]["events"], json!(2));
    assert_eq!(envelope["data"]["bytes"], json!(body.len() as u64));
    assert_eq!(
        envelope["data"]["digest"],
        json!(sha256_hex(body.as_bytes()))
    );
    assert_eq!(envelope["data"]["replay_integrity"], json!("ok"));
    Ok(())
}

#[test]
fn status_flags_a_truncated_tail() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    let ledger_path = dir.path().join(LEDGER);
    fs::create_dir_all(ledger_path.parent().ok_or("ledger path has no parent")?)?;

    let complete = format!(
        "{}\n",
        serde_json::to_string(&json!({ "id": "evt-1", "schema": "kaya.event/v0" }))?
    );
    let truncated = "{\"id\":\"evt-2\"";
    let body = format!("{complete}{truncated}");
    fs::write(&ledger_path, &body)?;

    let output = kaya(&dir).arg("status").output()?;
    assert!(
        output.status.success(),
        "status failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    let envelope = parse_envelope(&output);
    assert_success_envelope(&envelope);
    assert_eq!(
        envelope["data"]["events"],
        json!(1),
        "only the complete event line counts"
    );
    assert_eq!(envelope["data"]["bytes"], json!(body.len() as u64));
    assert_eq!(
        envelope["data"]["digest"],
        json!(sha256_hex(body.as_bytes()))
    );
    assert_eq!(
        envelope["data"]["replay_integrity"],
        json!("recovered-truncated-tail")
    );
    Ok(())
}

#[test]
fn status_without_ledger_is_a_labeled_error() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;

    let output = kaya(&dir).arg("status").output()?;
    assert_eq!(output.status.code(), Some(1));

    let envelope = parse_envelope(&output);
    assert_eq!(envelope["ok"], json!(false));
    assert_eq!(envelope["envelope_kind"], json!("error"));
    assert_eq!(envelope["data"], Value::Null);

    assert_eq!(
        envelope["error"]["label"],
        json!("missing-ledger"),
        "an absent ledger is the missing-ledger failure class"
    );

    let message = envelope["error"]["message"]
        .as_str()
        .ok_or("error envelope missing message")?;
    assert!(
        message.contains(LEDGER),
        "error message must name {LEDGER}: {message}"
    );
    assert!(
        message.contains("kaya init"),
        "error message must suggest `kaya init`: {message}"
    );
    Ok(())
}

#[test]
fn init_refuses_a_directory_at_the_ledger_path() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    let ledger_path = dir.path().join(LEDGER);
    fs::create_dir_all(&ledger_path)?;

    let output = kaya(&dir).arg("init").output()?;
    assert_eq!(output.status.code(), Some(1));

    let envelope = parse_envelope(&output);
    assert_eq!(envelope["ok"], json!(false));
    assert_eq!(envelope["envelope_kind"], json!("error"));
    assert_eq!(envelope["data"], Value::Null);
    assert_eq!(
        envelope["error"]["label"],
        json!("not-a-file"),
        "a non-file shadowing the ledger is the not-a-file failure class"
    );

    let message = envelope["error"]["message"]
        .as_str()
        .ok_or("error envelope missing message")?;
    assert!(
        message.contains(LEDGER),
        "error message must name {LEDGER}: {message}"
    );
    assert!(
        message.contains("not a regular ledger file"),
        "error message must say the path is not a regular ledger file: {message}"
    );
    assert!(
        ledger_path.is_dir(),
        "init must never replace a non-file with a ledger"
    );
    Ok(())
}

#[test]
fn unknown_subcommand_is_a_labeled_usage_error() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;

    let output = kaya(&dir).arg("frobnicate").output()?;
    assert_eq!(output.status.code(), Some(1));

    let envelope = parse_envelope(&output);
    assert_eq!(envelope["ok"], json!(false));
    assert_eq!(envelope["envelope_kind"], json!("error"));
    assert_eq!(envelope["data"], Value::Null);
    assert_eq!(
        envelope["error"]["label"],
        json!("usage"),
        "argparse failures are the usage failure class"
    );

    let message = envelope["error"]["message"]
        .as_str()
        .ok_or("error envelope missing message")?;
    assert!(
        message.contains("frobnicate"),
        "usage message must name the offending subcommand: {message}"
    );
    Ok(())
}

#[test]
fn close_typo_gets_the_suite_standard_suggestion() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;

    let output = kaya(&dir).arg("statu").output()?;
    assert_eq!(output.status.code(), Some(1));

    let envelope = parse_envelope(&output);
    assert_eq!(envelope["ok"], json!(false));
    assert_eq!(envelope["envelope_kind"], json!("error"));
    assert_eq!(envelope["error"]["label"], json!("usage"));

    let message = envelope["error"]["message"]
        .as_str()
        .ok_or("error envelope missing message")?;
    assert!(
        message.contains("Unknown command 'statu'. Did you mean 'status'?"),
        "close typo carries the genesis suite-standard sentence: {message}"
    );
    assert!(
        !message.contains("tip: a similar subcommand exists"),
        "clap's private tip line is replaced, not duplicated: {message}"
    );
    Ok(())
}

#[test]
fn distant_unknown_word_keeps_the_bare_clap_text() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;

    let output = kaya(&dir).arg("xylophone").output()?;

    let envelope = parse_envelope(&output);
    let message = envelope["error"]["message"]
        .as_str()
        .ok_or("error envelope missing message")?;
    assert!(
        !message.contains("Did you mean"),
        "a distant unknown word gains no invented hint: {message}"
    );
    assert!(
        !message.contains("tip: a similar subcommand exists"),
        "clap found no close match either, so no tip appears: {message}"
    );
    Ok(())
}

#[test]
fn version_json_prints_version_envelope() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;

    let output = kaya(&dir).arg("--version").arg("--json").output()?;
    assert_eq!(output.status.code(), Some(0));

    let envelope = parse_envelope(&output);
    assert_eq!(envelope["ok"], json!(true));
    assert_eq!(envelope["envelope_kind"], json!("version"));
    assert_eq!(envelope["data"]["name"], json!("kaya"));
    assert_eq!(
        envelope["data"]["version"],
        json!(env!("CARGO_PKG_VERSION"))
    );
    Ok(())
}

#[test]
fn help_and_version_stay_human_readable_and_succeed() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;

    let help = kaya(&dir).arg("--help").output()?;
    assert_eq!(help.status.code(), Some(0));
    let help_text = String::from_utf8_lossy(&help.stdout);
    assert!(
        help_text.contains("Usage"),
        "--help must print clap's usage text, not an envelope: {help_text}"
    );

    let version = kaya(&dir).arg("--version").output()?;
    assert_eq!(version.status.code(), Some(0));
    assert!(
        String::from_utf8_lossy(&version.stdout).contains(env!("CARGO_PKG_VERSION")),
        "--version must print the version"
    );
    Ok(())
}

#[test]
fn feedback_dry_run_prints_fallback_envelope() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;

    let output = kaya(&dir)
        .arg("feedback")
        .arg("bug")
        .arg("--dry-run")
        .write_stdin("Crash on init\nwith stack trace\n")
        .output()?;
    assert_eq!(output.status.code(), Some(0));

    let envelope = parse_envelope(&output);
    assert_success_envelope(&envelope);
    assert_eq!(envelope["envelope_kind"], json!("feedback"));
    assert_eq!(envelope["data"]["outcome"], json!("fallback"));
    let url = envelope["data"]["url"]
        .as_str()
        .ok_or("envelope missing url")?;
    assert!(
        url.ends_with("charly-vibes/kaya/issues/new"),
        "dry-run fallback URL names the kaya repo: {url}"
    );
    Ok(())
}

#[test]
fn feedback_unknown_kind_is_a_labeled_error() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;

    let output = kaya(&dir).arg("feedback").arg("frotz").output()?;
    assert_eq!(output.status.code(), Some(1));

    let envelope = parse_envelope(&output);
    assert_eq!(envelope["envelope_kind"], json!("error"));
    assert_eq!(envelope["error"]["label"], json!("kaya.feedback"));
    assert!(
        envelope["error"]["message"]
            .as_str()
            .is_some_and(|m| m.contains("unknown kind")),
        "message names the invalid kind: {envelope}"
    );
    Ok(())
}

#[test]
fn feedback_from_last_error_without_record_errors() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;

    let output = kaya(&dir)
        .arg("feedback")
        .arg("bug")
        .arg("--from-last-error")
        .arg("--dry-run")
        .output()?;
    assert_eq!(output.status.code(), Some(1));

    let envelope = parse_envelope(&output);
    assert_eq!(envelope["error"]["label"], json!("kaya.feedback"));
    assert!(
        envelope["error"]["message"]
            .as_str()
            .is_some_and(|m| m.contains("No recent error recorded")),
        "message names the missing scratch record: {envelope}"
    );
    Ok(())
}

// ---------------------------------------------------------------------------
// Scratch error recording: the record `kaya feedback --from-last-error` reads
// ---------------------------------------------------------------------------

/// The scratch cache directory a command sees with `XDG_CACHE_HOME=cache`.
fn scratch_last_record(
    cache: &Path,
    command: &mut Command,
) -> Result<Value, Box<dyn std::error::Error>> {
    command.env("XDG_CACHE_HOME", cache);
    command.output()?;
    let path = cache.join("kaya/errors.jsonl");
    let text = fs::read_to_string(&path).map_err(|error| {
        format!(
            "the scratch record is written to {}: {error}",
            path.display()
        )
    })?;
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(
        lines.len(),
        1,
        "one error records exactly one scratch line: {text}"
    );
    Ok(serde_json::from_str(lines[0])?)
}

#[test]
fn failure_records_last_error_scratch() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    let cache = tempfile::tempdir()?;

    // No ledger: `kaya status` exits 1 with the missing-ledger error class.
    let record = scratch_last_record(cache.path(), kaya(&dir).args(["status"]))?;
    assert_eq!(record["exit"], json!(1));
    assert_eq!(record["kind"], json!("missing-ledger"));
    let message = record["message"].as_str().ok_or("record missing message")?;
    assert!(message.contains("kaya init"), "{message}");
    let argv = record["argv"].as_array().ok_or("record missing argv")?;
    assert!(
        argv[0].as_str().is_some_and(|arg| arg.ends_with("kaya")),
        "argv[0] is the kaya binary: {argv:?}"
    );
    assert!(argv.iter().any(|arg| arg == "status"), "{argv:?}");
    Ok(())
}

#[test]
fn feedback_from_last_error_reads_the_scratch_record() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    let cache = tempfile::tempdir()?;

    scratch_last_record(cache.path(), kaya(&dir).args(["status"]))?;

    let mut command = kaya(&dir);
    command.env("XDG_CACHE_HOME", cache.path());
    let output = command
        .args(["feedback", "question", "--from-last-error", "--dry-run"])
        .output()?;
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        output.status.success() && stderr.contains("kaya init"),
        "the dry run body carries the recorded message: {stderr}"
    );
    Ok(())
}

#[test]
fn success_records_no_scratch() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    let cache = tempfile::tempdir()?;

    let mut command = kaya(&dir);
    command.env("XDG_CACHE_HOME", cache.path());
    let init = command.args(["init"]).output()?;
    assert!(init.status.success());
    let mut command = kaya(&dir);
    command.env("XDG_CACHE_HOME", cache.path());
    let status = command.args(["status"]).output()?;
    assert!(status.status.success());

    assert!(
        !cache.path().join("kaya/errors.jsonl").exists(),
        "an ok envelope writes no scratch record"
    );
    Ok(())
}

#[test]
fn check_usage_exit_2_records_scratch() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    let cache = tempfile::tempdir()?;

    let mut command = kaya(&dir);
    command.env("XDG_CACHE_HOME", cache.path());
    let output = command.args(["check", "--bogus-flag"]).output()?;
    assert_eq!(output.status.code(), Some(2));

    let record: Value =
        serde_json::from_str(&fs::read_to_string(cache.path().join("kaya/errors.jsonl"))?)?;
    assert_eq!(record["exit"], json!(2));
    assert_eq!(record["kind"], json!("kaya.verification.usage"));
    Ok(())
}
