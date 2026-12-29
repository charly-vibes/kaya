//! Integration tests for the CLI pipeline: `import`, `build`, `publish`,
//! `promote`, `challenge`, and the `status` proposal counter.
//!
//! Every case drives the real binary in a tempfile project, writes its own
//! fixture tree, and reads the one JSON envelope each invocation prints.

use serde_json::{Value, json};

mod common;

use common::{kaya, parse_envelope};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::process::Command as StdCommand;
use std::time::{Duration, SystemTime};
use tempfile::TempDir;

use kaya::projection::report::BRIEF_BLOCK;
use kaya::publication::admission;

const LEDGER: &str = ".kaya/ledger.jsonl";
const INDEX: &str = "docs/research/index.md";

fn run(dir: &TempDir, args: &[&str]) -> Result<std::process::Output, Box<dyn std::error::Error>> {
    Ok(kaya(dir).args(args).output()?)
}

fn import_wai(dir: &TempDir) -> Result<std::process::Output, Box<dyn std::error::Error>> {
    run(dir, &["import", "wai"])
}

fn promote(
    dir: &TempDir,
    assertion_id: &str,
    actor: &str,
) -> Result<std::process::Output, Box<dyn std::error::Error>> {
    run(dir, &["promote", assertion_id, "--actor", actor])
}

fn challenge(
    dir: &TempDir,
    conclusion_id: &str,
    events: &[&str],
    actor: &str,
) -> Result<std::process::Output, Box<dyn std::error::Error>> {
    let mut args = vec!["challenge", conclusion_id, "--events"];
    args.extend(events.iter().copied());
    args.push("--actor");
    args.push(actor);
    run(dir, &args)
}

#[track_caller]
fn assert_success(output: &std::process::Output) -> Result<Value, Box<dyn std::error::Error>> {
    assert!(
        output.status.success(),
        "expected success (exit {:?}); stderr: {}",
        output.status.code(),
        String::from_utf8_lossy(&output.stderr)
    );
    let envelope = parse_envelope(output);
    assert_eq!(envelope["ok"], json!(true));
    assert!(
        !envelope
            .as_object()
            .ok_or("envelope is a JSON object")?
            .contains_key("error"),
        "success envelopes omit the error field"
    );
    Ok(envelope)
}

#[track_caller]
fn assert_failure(output: &std::process::Output) -> Result<Value, Box<dyn std::error::Error>> {
    assert_eq!(
        output.status.code(),
        Some(1),
        "expected exit 1; stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let envelope = parse_envelope(output);
    assert_eq!(envelope["ok"], json!(false));
    assert_eq!(envelope["envelope_kind"], json!("error"));
    assert_eq!(envelope["data"], Value::Null);
    Ok(envelope)
}

fn event_line(event: &Value) -> Result<String, Box<dyn std::error::Error>> {
    Ok(format!("{}\n", serde_json::to_string(event)?))
}

fn init(dir: &TempDir) -> Result<(), Box<dyn std::error::Error>> {
    assert_success(&run(dir, &["init"])?)?;

    Ok(())
}

fn write_wai_design(dir: &TempDir, name: &str) -> Result<(), Box<dyn std::error::Error>> {
    let path = dir
        .path()
        .join(".wai")
        .join("projects")
        .join("kaya")
        .join("designs")
        .join(name);
    fs::create_dir_all(path.parent().ok_or("design dir")?)?;
    fs::write(&path, "# design\n")?;

    Ok(())
}

fn write_ledger(dir: &TempDir, lines: &[String]) -> Result<(), Box<dyn std::error::Error>> {
    let path = dir.path().join(LEDGER);
    fs::create_dir_all(path.parent().ok_or("ledger dir")?)?;
    fs::write(&path, lines.concat())?;

    Ok(())
}

fn ledger_lines(dir: &TempDir) -> Result<Vec<String>, Box<dyn std::error::Error>> {
    Ok(fs::read_to_string(dir.path().join(LEDGER))?
        .lines()
        .map(str::to_owned)
        .collect())
}

/// Bytes between a generated block's begin and end markers.
fn generated_block_body(doc: &str, name: &str) -> String {
    let begin = format!("<!-- kaya:begin generated:{name} -->");
    let end = format!("<!-- kaya:end generated:{name} -->");
    let start = doc
        .find(&begin)
        .unwrap_or_else(|| panic!("the document carries the {name} block: {doc}"))
        + begin.len();
    let stop = doc[start..]
        .find(&end)
        .unwrap_or_else(|| panic!("the {name} block is closed: {doc}"))
        + start;
    doc[start..stop].to_string()
}

fn kaya_event(
    id: &str,
    event_type: &str,
    subject: (&str, &str),
    actor: (&str, &str),
    data: Value,
    provenance: (&str, &str, &str),
    artifacts: &[&str],
) -> Value {
    json!({
        "id": id,
        "schema": "kaya.event/v0",
        "type": event_type,
        "timestamp": "2026-11-16T10:00:00Z",
        "actor": { "type": actor.0, "name": actor.1 },
        "subject": { "type": subject.0, "id": subject.1 },
        "data": data,
        "provenance": {
            "tool": provenance.0,
            "version": provenance.1,
            "reference": provenance.2
        },
        "artifacts": artifacts,
    })
}

fn run_correction(event_id: &str, run_id: &str, supersedes: &str, passed: u64) -> Value {
    let mut correction = kaya_event(
        event_id,
        "experiment.run.completed",
        ("Run", run_id),
        ("tool", "test-runner"),
        json!({ "passed": passed, "failed": 0, "ignored": 0, "total": passed }),
        ("test-runner", "libtest-json", "target/run.jsonl"),
        &[],
    );
    correction["data"]["supersedes"] = json!(supersedes);
    correction
}

fn git(dir: &TempDir, args: &[&str]) -> Result<(), Box<dyn std::error::Error>> {
    let output = StdCommand::new("git")
        .current_dir(dir.path())
        .args(args)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_SYSTEM", "/dev/null")
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .env_remove("GIT_INDEX_FILE")
        .env("GIT_AUTHOR_NAME", "kaya")
        .env("GIT_AUTHOR_EMAIL", "kaya@example.com")
        .env("GIT_COMMITTER_NAME", "kaya")
        .env("GIT_COMMITTER_EMAIL", "kaya@example.com")
        .output()?;
    assert!(
        output.status.success(),
        "git {args:?} failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    Ok(())
}

fn commit_ledger(dir: &TempDir) -> Result<(), Box<dyn std::error::Error>> {
    git(dir, &["init", "--quiet"])?;
    git(dir, &["add", LEDGER])?;
    git(dir, &["commit", "--quiet", "--message", "record ledger"])?;

    Ok(())
}

fn record_assertion(
    dir: &TempDir,
    id: &str,
    text: &str,
    cites: &[&str],
) -> Result<(), Box<dyn std::error::Error>> {
    let line = event_line(&kaya_event(
        id,
        "promotion.assertion.recorded",
        ("assertion", id),
        ("human", "alice"),
        json!({ "text": text, "status": "proposed", "event_ids": cites, "machine_proposed": false }),
        ("kaya", "0.1.0", id),
        &[],
    ))?;
    write_ledger(dir, &[line])?;

    Ok(())
}

#[test]
fn import_wai_appends_each_event_once() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    init(&dir)?;
    write_wai_design(&dir, "x.md")?;

    let first = assert_success(&import_wai(&dir)?)?;
    assert_eq!(first["envelope_kind"], json!("import"));
    assert_eq!(first["data"]["source"], json!("wai"));
    assert_eq!(first["data"]["events"], json!(1));
    assert_eq!(first["data"]["appended"], json!(1));
    assert_eq!(first["data"]["duplicates"], json!(0));
    assert_eq!(first["data"]["ledger"], json!(LEDGER));

    let stored = ledger_lines(&dir)?;
    assert_eq!(stored.len(), 1, "one artifact yields one ledger line");
    let event: Value = serde_json::from_str(&stored[0])?;
    assert_eq!(event["schema"], json!("kaya.event/v0"));
    assert_eq!(event["type"], json!("capture.artifact.observed"));
    assert_eq!(
        event["data"]["path"],
        json!(".wai/projects/kaya/designs/x.md")
    );

    let second = assert_success(&import_wai(&dir)?)?;
    assert_eq!(second["envelope_kind"], json!("import"));
    assert_eq!(second["data"]["events"], json!(1));
    assert_eq!(second["data"]["appended"], json!(0));
    assert_eq!(second["data"]["duplicates"], json!(1));
    assert_eq!(
        ledger_lines(&dir)?.len(),
        1,
        "a duplicate import never appends"
    );

    Ok(())
}

#[test]
fn reimport_of_unchanged_tree_appends_nothing() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    init(&dir)?;
    write_wai_design(&dir, "2026-11-24-design.md")?;

    let first = assert_success(&import_wai(&dir)?)?;
    assert_eq!(first["data"]["appended"], json!(1));

    let second = assert_success(&import_wai(&dir)?)?;
    assert_eq!(second["data"]["appended"], json!(0));
    assert_eq!(second["data"]["duplicates"], json!(1));
    assert_eq!(
        ledger_lines(&dir)?.len(),
        1,
        "unchanged tree appends nothing"
    );

    Ok(())
}

#[test]
fn edited_record_yields_correction_never_id_reuse() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    init(&dir)?;
    write_wai_design(&dir, "2026-11-24-design.md")?;

    let first = assert_success(&import_wai(&dir)?)?;
    assert_eq!(first["data"]["appended"], json!(1));

    let before = ledger_lines(&dir)?;
    assert_eq!(before.len(), 1, "one artifact yields one ledger line");
    let original: Value = serde_json::from_str(&before[0])?;
    let original_id = original["id"].as_str().ok_or("event carries an id")?;

    // Same path keeps the declared timestamp; only the content changes.
    let path = dir
        .path()
        .join(".wai")
        .join("projects")
        .join("kaya")
        .join("designs")
        .join("2026-11-24-design.md");
    fs::write(&path, "# revised heading\n")?;

    let correction = assert_success(&import_wai(&dir)?)?;
    assert_eq!(correction["data"]["appended"], json!(1));

    let after = ledger_lines(&dir)?;
    assert_eq!(after.len(), 2, "the correction appends exactly one line");
    assert_eq!(
        after[0], before[0],
        "the ledger is append-only: the original line is untouched"
    );
    let correction_event: Value = serde_json::from_str(&after[1])?;
    let correction_id = correction_event["id"]
        .as_str()
        .ok_or("correction carries an id")?;
    assert_ne!(
        correction_id, original_id,
        "a correction mints a fresh id, never reuses the original"
    );
    assert_eq!(
        correction_event["data"]["supersedes"], original["id"],
        "the correction points back at the record it replaces"
    );
    assert_eq!(
        correction_event["data"]["title"],
        json!("revised heading"),
        "the title is the first # heading, minus its marker"
    );

    let replay = assert_success(&import_wai(&dir)?)?;
    assert_eq!(replay["data"]["appended"], json!(0));
    assert_eq!(replay["data"]["duplicates"], json!(1));

    Ok(())
}

#[test]
fn corrected_state_revisit_mints_fresh_correction_and_replays_stable()
-> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    init(&dir)?;
    write_wai_design(&dir, "2026-11-24-design.md")?;

    let design_path = dir
        .path()
        .join(".wai")
        .join("projects")
        .join("kaya")
        .join("designs")
        .join("2026-11-24-design.md");

    // "# design" -> "# revised heading" -> "# design" -> no change.
    let first = assert_success(&import_wai(&dir)?)?;
    assert_eq!(first["data"]["appended"], json!(1));
    let original: Value = serde_json::from_str(&ledger_lines(&dir)?[0])?;
    let original_id = original["id"]
        .as_str()
        .ok_or("event carries an id")?
        .to_owned();

    fs::write(&design_path, "# revised heading\n")?;
    let second = assert_success(&import_wai(&dir)?)?;
    assert_eq!(second["data"]["appended"], json!(1));
    let revised: Value = serde_json::from_str(&ledger_lines(&dir)?[1])?;
    let revised_id = revised["id"]
        .as_str()
        .ok_or("correction carries an id")?
        .to_owned();
    assert_eq!(revised["data"]["supersedes"], original["id"]);

    // Back to the original heading: a fresh correction must override the
    // stored correction B, not collide with either existing id.
    fs::write(&design_path, "# design\n")?;
    let third = assert_success(&import_wai(&dir)?)?;
    assert_eq!(third["data"]["appended"], json!(1));
    let before = ledger_lines(&dir)?;
    assert_eq!(before.len(), 3, "the revisit appends exactly one line");
    let revisit: Value = serde_json::from_str(&before[2])?;
    let revisit_id = revisit["id"].as_str().ok_or("correction carries an id")?;
    assert_ne!(revisit_id, original_id, "never reuses the original id");
    assert_ne!(
        revisit_id, revised_id,
        "a revisit mints a fresh correction id"
    );
    assert_eq!(revisit["data"]["supersedes"], original["id"]);
    assert_eq!(
        revisit["data"]["title"],
        json!("design"),
        "the correction restores the original heading"
    );

    // No change: the whole journey replays byte-identically.
    let fourth = assert_success(&import_wai(&dir)?)?;
    assert_eq!(fourth["data"]["appended"], json!(0));
    assert_eq!(
        fourth["data"]["duplicates"],
        json!(1),
        "the replay lands on the stored correction byte-identically"
    );
    assert_eq!(
        ledger_lines(&dir)?.len(),
        3,
        "no further lines are appended"
    );
    let lines = ledger_lines(&dir)?;
    assert_eq!(lines[0], before[0], "the original line is untouched");
    let mut correction_ids: Vec<String> = Vec::new();
    for line in [&lines[1], &lines[2]] {
        let parsed: Value = serde_json::from_str(line)?;
        correction_ids.push(
            parsed["id"]
                .as_str()
                .ok_or("correction carries an id")?
                .to_owned(),
        );
    }
    assert_ne!(correction_ids[0], correction_ids[1]);

    Ok(())
}

#[test]
fn reimport_of_drifted_dateless_artifact_appends_nothing() -> Result<(), Box<dyn std::error::Error>>
{
    let dir = tempfile::tempdir()?;
    init(&dir)?;
    write_wai_design(&dir, "design-notes.md")?;

    let path = dir
        .path()
        .join(".wai")
        .join("projects")
        .join("kaya")
        .join("designs")
        .join("design-notes.md");

    let first = assert_success(&import_wai(&dir)?)?;
    assert_eq!(first["data"]["appended"], json!(1));

    let before = ledger_lines(&dir)?;
    assert_eq!(before.len(), 1, "one artifact yields one ledger line");

    // Drift the mtime without touching a single byte: a date-less artifact's
    // identity must not depend on the filesystem timestamp.
    let file = fs::File::options().write(true).open(&path)?;
    file.set_modified(SystemTime::now() + Duration::from_secs(60))?;

    let second = assert_success(&import_wai(&dir)?)?;
    assert_eq!(
        second["data"]["appended"],
        json!(0),
        "drifted mtime alone must not mint a new event"
    );
    assert_eq!(second["data"]["duplicates"], json!(1));
    let after = ledger_lines(&dir)?;
    assert_eq!(after.len(), 1, "unchanged bytes append nothing");
    assert_eq!(
        after[0], before[0],
        "the ledger is append-only: the original line is untouched"
    );

    Ok(())
}

#[test]
fn edited_dateless_artifact_supersedes_previous_observation()
-> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    init(&dir)?;
    write_wai_design(&dir, "design-notes.md")?;

    let path = dir
        .path()
        .join(".wai")
        .join("projects")
        .join("kaya")
        .join("designs")
        .join("design-notes.md");

    let first = assert_success(&import_wai(&dir)?)?;
    assert_eq!(first["data"]["appended"], json!(1));

    let before = ledger_lines(&dir)?;
    assert_eq!(before.len(), 1, "one artifact yields one ledger line");
    let original: Value = serde_json::from_str(&before[0])?;
    let original_id = original["id"].as_str().ok_or("event carries an id")?;

    fs::write(&path, "# revised heading\n")?;
    let file = fs::File::options().write(true).open(&path)?;
    file.set_modified(SystemTime::now() + Duration::from_secs(60))?;

    let correction = assert_success(&import_wai(&dir)?)?;
    assert_eq!(
        correction["data"]["appended"],
        json!(1),
        "the correction appends exactly one line, never two"
    );

    let after = ledger_lines(&dir)?;
    assert_eq!(after.len(), 2, "one observation and one correction");
    assert_eq!(
        after[0], before[0],
        "the ledger is append-only: the original line is untouched"
    );
    let correction_event: Value = serde_json::from_str(&after[1])?;
    let correction_id = correction_event["id"]
        .as_str()
        .ok_or("correction carries an id")?;
    assert_ne!(
        correction_id, original_id,
        "a correction mints a fresh id, never reuses the original"
    );
    assert_eq!(
        correction_event["data"]["supersedes"], original["id"],
        "the correction points back at the record it replaces"
    );
    assert_eq!(
        correction_event["data"]["title"],
        json!("revised heading"),
        "the title is the first # heading, minus its marker"
    );

    let replay = assert_success(&import_wai(&dir)?)?;
    assert_eq!(replay["data"]["appended"], json!(0));
    assert_eq!(
        replay["data"]["duplicates"],
        json!(1),
        "the replay lands on the stored correction byte-identically"
    );

    Ok(())
}

#[test]
fn revert_to_original_heading_mints_correction() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    init(&dir)?;
    write_wai_design(&dir, "2026-11-24-design.md")?;
    let design_path = dir
        .path()
        .join(".wai")
        .join("projects")
        .join("kaya")
        .join("designs")
        .join("2026-11-24-design.md");

    assert_success(&import_wai(&dir)?)?;
    let original: Value = serde_json::from_str(&ledger_lines(&dir)?[0])?;
    let original_id = original["id"].as_str().ok_or("event carries an id")?;

    fs::write(&design_path, "# revised heading\n")?;
    assert_success(&import_wai(&dir)?)?;
    assert_eq!(ledger_lines(&dir)?.len(), 2);

    // Revert the file to the original heading and import.
    fs::write(&design_path, "# design\n")?;
    let revert = assert_success(&import_wai(&dir)?)?;
    assert_eq!(revert["data"]["appended"], json!(1));
    let lines = ledger_lines(&dir)?;
    assert_eq!(lines.len(), 3);
    let correction: Value = serde_json::from_str(&lines[2])?;
    assert_eq!(correction["data"]["supersedes"], original["id"]);
    assert_eq!(correction["data"]["title"], json!("design"));
    assert_ne!(
        correction["id"]
            .as_str()
            .ok_or("correction carries an id")?,
        original_id,
        "the revert mints a fresh correction id"
    );

    // Importing again replays without appending.
    let replay = assert_success(&import_wai(&dir)?)?;
    assert_eq!(replay["data"]["appended"], json!(0));
    assert_eq!(
        replay["data"]["duplicates"],
        json!(1),
        "the replay lands on the stored correction byte-identically"
    );

    Ok(())
}

#[test]
fn import_without_a_ledger_is_a_missing_ledger_error() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;

    let envelope = assert_failure(&import_wai(&dir)?)?;
    assert_eq!(envelope["error"]["label"], json!("missing-ledger"));
    let message = envelope["error"]["message"]
        .as_str()
        .ok_or("error envelopes carry a message")?;
    assert!(
        message.contains("kaya init"),
        "the message must suggest `kaya init`: {message}"
    );
    assert!(
        !dir.path().join(LEDGER).exists(),
        "import must not create a missing ledger"
    );

    Ok(())
}

#[test]
fn failed_import_writes_no_events_to_the_ledger() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    init(&dir)?;
    write_wai_design(&dir, "x.md")?;

    let unparsable = dir
        .path()
        .join(".wai/projects/kaya/research/undated-binary.md");
    fs::create_dir_all(unparsable.parent().ok_or("research dir")?)?;
    fs::write(&unparsable, [0xff_u8, 0xfe])?;

    let envelope = assert_failure(&import_wai(&dir)?)?;
    assert_eq!(
        envelope["error"]["label"],
        json!("kaya.adapters.failure_atomic")
    );
    let message = envelope["error"]["message"]
        .as_str()
        .ok_or("error envelopes carry a message")?;
    assert!(message.contains("wai"), "names the source: {message}");
    assert!(
        message.contains("undated-binary.md"),
        "names the record: {message}"
    );
    assert!(
        ledger_lines(&dir)?.is_empty(),
        "a failed adapter run appends no events"
    );

    Ok(())
}

#[test]
fn build_writes_index_with_generated_block_and_artifact() -> Result<(), Box<dyn std::error::Error>>
{
    let dir = tempfile::tempdir()?;
    init(&dir)?;
    write_wai_design(&dir, "x.md")?;
    assert_success(&import_wai(&dir)?)?;

    let built = assert_success(&run(&dir, &["build", "--allow-uncommitted"])?)?;
    assert_eq!(built["envelope_kind"], json!("build"));
    assert_eq!(built["data"]["out"], json!("docs/research"));
    assert_eq!(built["data"]["pending_proposals"], json!(0));
    assert_eq!(built["data"]["stale"], json!([]));
    assert!(
        built["data"]["ledger_digest"].is_string(),
        "build surfaces the ledger digest so callers can pin it: {built}"
    );
    assert_eq!(
        built["data"]["events"],
        json!(1),
        "build reports the number of ledger events it compiled"
    );
    let recomputed = built["data"]["recomputed"]
        .as_array()
        .ok_or("recomputed is a list")?;
    assert!(
        recomputed
            .iter()
            .any(|name| name == "orientation.research-map"),
        "a fresh research map is recomputed: {recomputed:?}"
    );

    let index = fs::read_to_string(dir.path().join(INDEX))?;
    assert!(
        index.contains("<!-- kaya:begin generated:orientation.research-map -->"),
        "index carries the generated block marker: {index}"
    );
    assert!(
        index.contains(".wai/projects/kaya/designs/x.md"),
        "index lists the observed artifact: {index}"
    );

    let again = assert_success(&run(&dir, &["build", "--allow-uncommitted"])?)?;
    let unchanged = again["data"]["unchanged"]
        .as_array()
        .ok_or("unchanged is a list")?;
    assert!(
        unchanged
            .iter()
            .any(|name| name == "orientation.research-map"),
        "a byte-identical rebuild is unchanged: {unchanged:?}"
    );
    assert_eq!(
        again["data"]["recomputed"],
        json!([]),
        "nothing is rewritten when the block matches"
    );

    Ok(())
}

#[test]
fn build_writes_one_report_per_experiment() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    init(&dir)?;
    let experiment = event_line(&kaya_event(
        "entity-1",
        "model.entity.created",
        ("Experiment", "kaya/Experiment/exp-one"),
        ("human", "alice"),
        json!({ "attributes": { "title": "Exp One" } }),
        ("kaya", "0.1.0", "entity-1"),
        &[],
    ))?;
    let other_project = event_line(&kaya_event(
        "entity-2",
        "model.entity.created",
        ("Experiment", "alpha/Experiment/exp-one"),
        ("human", "alice"),
        json!({ "attributes": { "title": "Other Exp One" } }),
        ("kaya", "0.1.0", "entity-2"),
        &[],
    ))?;
    // Each experiment declares intent, so a specification block renders.
    let question = event_line(&kaya_event(
        "entity-3",
        "model.entity.created",
        ("Question", "kaya/Question/q-one"),
        ("human", "alice"),
        json!({ "attributes": { "title": "Q One" } }),
        ("kaya", "0.1.0", "entity-3"),
        &[],
    ))?;
    let other_question = event_line(&kaya_event(
        "entity-4",
        "model.entity.created",
        ("Question", "alpha/Question/q-one"),
        ("human", "alice"),
        json!({ "attributes": { "title": "Other Q One" } }),
        ("kaya", "0.1.0", "entity-4"),
        &[],
    ))?;
    let investigates = event_line(&kaya_event(
        "rel-1",
        "model.relationship.asserted",
        ("Relationship", "kaya/Question/q-one"),
        ("human", "alice"),
        json!({ "relationship": "investigates", "from": "kaya/Question/q-one", "to": "kaya/Experiment/exp-one" }),
        ("kaya", "0.1.0", "rel-1"),
        &[],
    ))?;
    let other_investigates = event_line(&kaya_event(
        "rel-2",
        "model.relationship.asserted",
        ("Relationship", "alpha/Question/q-one"),
        ("human", "alice"),
        json!({ "relationship": "investigates", "from": "alpha/Question/q-one", "to": "alpha/Experiment/exp-one" }),
        ("kaya", "0.1.0", "rel-2"),
        &[],
    ))?;
    write_ledger(
        &dir,
        &[
            experiment,
            other_project,
            question,
            other_question,
            investigates,
            other_investigates,
        ],
    )?;

    let built = assert_success(&run(&dir, &["build", "--allow-uncommitted"])?)?;
    let recomputed = built["data"]["recomputed"]
        .as_array()
        .ok_or("recomputed is a list")?;
    for name in [
        "exploration.experiment-specification:kaya/Experiment/exp-one",
        "exploration.experiment-specification:alpha/Experiment/exp-one",
    ] {
        assert!(
            recomputed.iter().any(|candidate| candidate == name),
            "each specification block has a distinct summary name ({name}): {recomputed:?}"
        );
    }

    for path in [
        "docs/research/experiments/kaya-Experiment-exp-one.md",
        "docs/research/experiments/alpha-Experiment-exp-one.md",
    ] {
        let report = fs::read_to_string(dir.path().join(path))
            .unwrap_or_else(|err| panic!("the report path sanitizes every id for {path}: {err}"));
        assert!(
            report.contains("<!-- kaya:begin generated:exploration.experiment-specification -->"),
            "report carries the specification block marker: {report}"
        );
        assert!(
            !report.contains("exploration.experiment-record"),
            "an experiment with no runs writes no record block: {report}"
        );
    }

    let sources = built["data"]["sources"]
        .as_object()
        .ok_or("build exposes the merged source map")?;
    assert!(
        sources.contains_key("exploration.experiment-specification:kaya/Experiment/exp-one")
            && sources
                .contains_key("exploration.experiment-specification:alpha/Experiment/exp-one"),
        "each report has its own source-map entry: {sources:?}"
    );

    let index = fs::read_to_string(dir.path().join(INDEX))?;
    assert!(
        index.contains("kaya/Experiment/exp-one") && index.contains("alpha/Experiment/exp-one"),
        "index lists both experiments: {index}"
    );
    assert!(
        index.contains("_4 nodes from 6 events._"),
        "the index summary counts rendered nodes and ledger events: {index}"
    );

    Ok(())
}

#[test]
fn build_writes_understanding_from_recorded_records() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    init(&dir)?;
    // Run and Artifact records exist, so the findings-and-analysis block
    // proves it renders only its own kind: neither id nor path may leak.
    let lines = [
        event_line(&kaya_event(
            "entity-1",
            "model.entity.created",
            ("Finding", "kaya/Finding/f-hit-rate"),
            ("human", "alice"),
            json!({ "attributes": { "title": "Cache hit rate rose" } }),
            ("kaya", "0.1.0", "entity-1"),
            &[],
        ))?,
        event_line(&kaya_event(
            "entity-2",
            "model.entity.created",
            ("Decision", "kaya/Decision/d-ship-cache"),
            ("human", "alice"),
            json!({ "attributes": { "title": "Ship the cache" } }),
            ("kaya", "0.1.0", "entity-2"),
            &[],
        ))?,
        event_line(&kaya_event(
            "entity-3",
            "model.entity.created",
            ("Source", "kaya/Source/src-cache-rs@abc123"),
            ("human", "alice"),
            json!({ "attributes": { "path": "src/cache.rs", "commit": "abc123" } }),
            ("kaya", "0.1.0", "entity-3"),
            &[],
        ))?,
        event_line(&kaya_event(
            "run-1",
            "experiment.run.completed",
            ("Run", "kaya/Run/run-1"),
            ("tool", "test-runner"),
            json!({ "passed": 3, "failed": 0, "ignored": 0, "total": 3 }),
            ("test-runner", "libtest-json", "target/run.jsonl"),
            &[],
        ))?,
        event_line(&kaya_event(
            "artifact-1",
            "capture.artifact.observed",
            ("Artifact", "kaya/Artifact/run-jsonl"),
            ("tool", "wai"),
            json!({ "kind": "reports", "path": "target/run.jsonl" }),
            ("wai", "2026.10.10", "target/run.jsonl"),
            &["target/run.jsonl"],
        ))?,
        event_line(&kaya_event(
            "rel-1",
            "model.relationship.asserted",
            ("Relationship", "kaya/Decision/d-ship-cache"),
            ("human", "alice"),
            json!({ "relationship": "influences", "from": "kaya/Decision/d-ship-cache", "to": "kaya/Finding/f-hit-rate" }),
            ("kaya", "0.1.0", "rel-1"),
            &[],
        ))?,
    ];
    write_ledger(&dir, &lines)?;

    let built = assert_success(&run(&dir, &["build", "--allow-uncommitted"])?)?;
    let recomputed = built["data"]["recomputed"]
        .as_array()
        .ok_or("recomputed is a list")?;
    for name in [
        "understanding.findings-and-analysis",
        "understanding.decision-record",
    ] {
        assert!(
            recomputed.iter().any(|candidate| candidate == name),
            "the build compiles the {name} block: {recomputed:?}"
        );
    }
    let omitted = built["data"]["omitted"]
        .as_array()
        .ok_or("omitted is a list")?;
    assert!(
        !omitted
            .iter()
            .any(|entry| entry["family"] == json!("understanding")),
        "a kind with records is never reported omitted: {omitted:?}"
    );

    let sources = built["data"]["sources"]
        .as_object()
        .ok_or("build exposes the merged source map")?;
    assert_eq!(
        sources["understanding.findings-and-analysis"],
        json!(["kaya/Finding/f-hit-rate"]),
        "the findings block's source map names the rendered finding: {sources:?}"
    );
    assert!(
        sources.contains_key("understanding.decision-record"),
        "the decision record has its own source-map entry: {sources:?}"
    );
    assert_eq!(
        sources["understanding.decision-record"],
        json!([
            "kaya/Decision/d-ship-cache",
            "kaya/Finding/f-hit-rate",
            "kaya/Source/src-cache-rs@abc123",
        ]),
        "the decision source map is exactly its decisions and evidence: {sources:?}"
    );
    for name in [
        "understanding.findings-and-analysis",
        "understanding.decision-record",
    ] {
        let ids = sources[name]
            .as_array()
            .unwrap_or_else(|| panic!("{name} maps to a list of ids: {sources:?}"));
        let mut leaks = false;
        for id in ids {
            let id = id.as_str().ok_or("every source id is a string")?;
            leaks = leaks || id.starts_with("kaya/Run/") || id.starts_with("kaya/Artifact/");
        }
        assert!(
            !leaks,
            "run and artifact ids stay out of the understanding source maps: {ids:?}"
        );
    }

    let understanding = fs::read_to_string(dir.path().join("docs/research/understanding.md"))?;
    let findings = generated_block_body(&understanding, "understanding.findings-and-analysis");
    assert!(
        findings.contains("- kaya/Finding/f-hit-rate — Cache hit rate rose"),
        "the findings block renders the recorded finding: {findings}"
    );
    for forbidden in [
        "kaya/Run/run-1",
        "### Runs",
        "kaya/Artifact/run-jsonl",
        "target/run.jsonl",
    ] {
        assert!(
            !findings.contains(forbidden),
            "run and artifact rows stay out of the findings block ({forbidden}): {findings}"
        );
    }

    let decisions = generated_block_body(&understanding, "understanding.decision-record");
    assert!(
        decisions.contains("- kaya/Decision/d-ship-cache — Ship the cache"),
        "the decision record renders the recorded decision: {decisions}"
    );
    assert!(
        decisions.contains("- kaya/Source/src-cache-rs@abc123 — src/cache.rs@abc123"),
        "evidence names the source revision as path@commit: {decisions}"
    );
    assert!(
        decisions.contains("- kaya/Finding/f-hit-rate — see kaya/Decision/d-ship-cache"),
        "the influences edge renders as a finding reference: {decisions}"
    );
    for forbidden in ["kaya/Run/run-1", "target/run.jsonl"] {
        assert!(
            !decisions.contains(forbidden),
            "run and artifact rows stay out of the decision record ({forbidden}): {decisions}"
        );
    }

    Ok(())
}

#[test]
fn build_flags_authored_understanding_prose_and_pins_the_decision_source_map()
-> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    init(&dir)?;
    let authored = "# Understanding notes\n\n\
        <!-- kaya:authored -->\n\
        The corrected run settled the cache question.\n\
        <!-- kaya:cites run-1 -->\n\
        <!-- kaya:end authored -->\n";
    fs::create_dir_all(dir.path().join("docs/research"))?;
    fs::write(dir.path().join("docs/research/understanding.md"), authored)?;

    // A run exists, is superseded, and produces an artifact: none of those
    // facts may leak into the understanding blocks or their source maps.
    let lines = [
        event_line(&kaya_event(
            "entity-1",
            "model.entity.created",
            ("Finding", "kaya/Finding/f-hit-rate"),
            ("human", "alice"),
            json!({ "attributes": { "title": "Cache hit rate rose" } }),
            ("kaya", "0.1.0", "entity-1"),
            &[],
        ))?,
        event_line(&kaya_event(
            "entity-2",
            "model.entity.created",
            ("Decision", "kaya/Decision/d-ship-cache"),
            ("human", "alice"),
            json!({ "attributes": { "title": "Ship the cache" } }),
            ("kaya", "0.1.0", "entity-2"),
            &[],
        ))?,
        event_line(&kaya_event(
            "entity-3",
            "model.entity.created",
            ("Source", "kaya/Source/src-cache-rs@abc123"),
            ("human", "alice"),
            json!({ "attributes": { "path": "src/cache.rs", "commit": "abc123" } }),
            ("kaya", "0.1.0", "entity-3"),
            &[],
        ))?,
        event_line(&kaya_event(
            "run-1",
            "experiment.run.completed",
            ("Run", "kaya/Run/run-1"),
            ("tool", "test-runner"),
            json!({ "passed": 3, "failed": 0, "ignored": 0, "total": 3 }),
            ("test-runner", "libtest-json", "target/run.jsonl"),
            &[],
        ))?,
        event_line(&run_correction(
            "correction-1",
            "kaya/Run/run-1",
            "run-1",
            4,
        ))?,
        event_line(&kaya_event(
            "artifact-1",
            "capture.artifact.observed",
            ("Artifact", "kaya/Artifact/run-jsonl"),
            ("tool", "wai"),
            json!({ "kind": "reports", "path": "target/run.jsonl" }),
            ("wai", "2026.10.10", "target/run.jsonl"),
            &["target/run.jsonl"],
        ))?,
        event_line(&kaya_event(
            "rel-1",
            "model.relationship.asserted",
            ("Relationship", "kaya/Decision/d-ship-cache"),
            ("human", "alice"),
            json!({ "relationship": "influences", "from": "kaya/Decision/d-ship-cache", "to": "kaya/Finding/f-hit-rate" }),
            ("kaya", "0.1.0", "rel-1"),
            &[],
        ))?,
    ];
    write_ledger(&dir, &lines)?;

    let built = assert_success(&run(&dir, &["build", "--allow-uncommitted"])?)?;

    assert_eq!(
        built["data"]["stale"],
        json!([{ "block": "authored-1", "evidence": ["run-1"] }]),
        "a correction under authored understanding prose produces a stale entry: {built}"
    );

    let sources = built["data"]["sources"]
        .as_object()
        .ok_or("build exposes the merged source map")?;
    assert_eq!(
        sources["understanding.decision-record"],
        json!([
            "kaya/Decision/d-ship-cache",
            "kaya/Finding/f-hit-rate",
            "kaya/Source/src-cache-rs@abc123",
        ]),
        "the decision source map names the decision, its evidence, and the source: {sources:?}"
    );
    assert_eq!(
        sources["understanding.findings-and-analysis"],
        json!(["kaya/Finding/f-hit-rate"]),
        "the findings source map names the rendered records only: {sources:?}"
    );
    for name in [
        "understanding.findings-and-analysis",
        "understanding.decision-record",
    ] {
        let ids = sources[name]
            .as_array()
            .unwrap_or_else(|| panic!("{name} maps to a list of ids: {sources:?}"));
        let mut leaks = false;
        for id in ids {
            let id = id.as_str().ok_or("every source id is a string")?;
            leaks = leaks || id.starts_with("kaya/Run/") || id.starts_with("kaya/Artifact/");
        }
        assert!(
            !leaks,
            "run and artifact ids stay out of the understanding source maps: {ids:?}"
        );
    }

    let understanding = fs::read_to_string(dir.path().join("docs/research/understanding.md"))?;
    assert!(
        understanding.starts_with(authored),
        "authored understanding prose is never rewritten: {understanding}"
    );
    let decisions = generated_block_body(&understanding, "understanding.decision-record");
    for forbidden in [
        "kaya/Run/run-1",
        "kaya/Artifact/run-jsonl",
        "target/run.jsonl",
    ] {
        assert!(
            !decisions.contains(forbidden),
            "run and artifact rows stay out of the decision record ({forbidden}): {decisions}"
        );
    }
    assert!(
        decisions.contains("- kaya/Source/src-cache-rs@abc123 — src/cache.rs@abc123"),
        "the pinned source renders once as path@commit: {decisions}"
    );

    Ok(())
}

#[test]
fn omitted_kinds_reported_once_in_build_envelope() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    init(&dir)?;
    let lines = [
        event_line(&kaya_event(
            "entity-1",
            "model.entity.created",
            ("Experiment", "kaya/Experiment/exp-one"),
            ("human", "alice"),
            json!({ "attributes": { "title": "Exp One" } }),
            ("kaya", "0.1.0", "entity-1"),
            &[],
        ))?,
        event_line(&kaya_event(
            "entity-2",
            "model.entity.created",
            ("Experiment", "kaya/Experiment/exp-two"),
            ("human", "alice"),
            json!({ "attributes": { "title": "Exp Two" } }),
            ("kaya", "0.1.0", "entity-2"),
            &[],
        ))?,
        event_line(&kaya_event(
            "entity-3",
            "model.entity.created",
            ("Question", "kaya/Question/q-one"),
            ("human", "alice"),
            json!({ "attributes": { "title": "Q One" } }),
            ("kaya", "0.1.0", "entity-3"),
            &[],
        ))?,
        event_line(&kaya_event(
            "entity-4",
            "model.entity.created",
            ("Question", "kaya/Question/q-two"),
            ("human", "alice"),
            json!({ "attributes": { "title": "Q Two" } }),
            ("kaya", "0.1.0", "entity-4"),
            &[],
        ))?,
        event_line(&kaya_event(
            "rel-1",
            "model.relationship.asserted",
            ("Relationship", "kaya/Question/q-one"),
            ("human", "alice"),
            json!({ "relationship": "investigates", "from": "kaya/Question/q-one", "to": "kaya/Experiment/exp-one" }),
            ("kaya", "0.1.0", "rel-1"),
            &[],
        ))?,
        event_line(&kaya_event(
            "rel-2",
            "model.relationship.asserted",
            ("Relationship", "kaya/Question/q-two"),
            ("human", "alice"),
            json!({ "relationship": "investigates", "from": "kaya/Question/q-two", "to": "kaya/Experiment/exp-two" }),
            ("kaya", "0.1.0", "rel-2"),
            &[],
        ))?,
        // Only exp-one has a run; exp-two has no records to report.
        event_line(&kaya_event(
            "run-1",
            "experiment.run.completed",
            ("Run", "kaya/Run/run-1"),
            ("tool", "test-runner"),
            json!({ "passed": 1, "failed": 0, "ignored": 0, "total": 1 }),
            ("test-runner", "libtest-json", "target/run.jsonl"),
            &[],
        ))?,
        event_line(&kaya_event(
            "rel-3",
            "model.relationship.asserted",
            ("Relationship", "kaya/Run/run-1"),
            ("human", "alice"),
            json!({ "relationship": "executes", "from": "kaya/Run/run-1", "to": "kaya/Experiment/exp-one" }),
            ("kaya", "0.1.0", "rel-3"),
            &[],
        ))?,
    ];
    write_ledger(&dir, &lines)?;

    let built = assert_success(&run(&dir, &["build", "--allow-uncommitted"])?)?;
    assert_eq!(
        built["data"]["omitted"],
        json!([
            {
                "family": "exploration",
                "kind": "experiment-record",
                "reason": "no-records",
            },
            {
                "family": "reuse-handoff",
                "kind": "handoff",
                "reason": "no-records",
            },
            {
                "family": "reuse-handoff",
                "kind": "knowledge-brief",
                "reason": "no-records",
            },
            {
                "family": "reuse-handoff",
                "kind": "reproduction-package",
                "reason": "no-records",
            },
            {
                "family": "reuse-handoff",
                "kind": "technical-reference",
                "reason": "no-records",
            },
            {
                "family": "understanding",
                "kind": "decision-record",
                "reason": "no-records",
            },
            {
                "family": "understanding",
                "kind": "findings-and-analysis",
                "reason": "no-records",
            },
        ]),
        "each omitted kind is named exactly once, sorted and deduplicated: {built}"
    );

    let recomputed = built["data"]["recomputed"]
        .as_array()
        .ok_or("recomputed is a list")?;
    assert!(
        recomputed
            .iter()
            .any(|name| name == "exploration.experiment-record:kaya/Experiment/exp-one"),
        "the experiment with a run writes a record block: {recomputed:?}"
    );
    assert!(
        !recomputed
            .iter()
            .any(|name| name == "exploration.experiment-record:kaya/Experiment/exp-two"),
        "an omitted kind has no summary key: {recomputed:?}"
    );

    let with_run = fs::read_to_string(
        dir.path()
            .join("docs/research/experiments/kaya-Experiment-exp-one.md"),
    )?;
    assert!(
        with_run.contains("<!-- kaya:begin generated:exploration.experiment-record -->"),
        "a kind with records keeps its block: {with_run}"
    );

    let without_run = fs::read_to_string(
        dir.path()
            .join("docs/research/experiments/kaya-Experiment-exp-two.md"),
    )?;
    assert!(
        without_run.contains("<!-- kaya:begin generated:exploration.experiment-specification -->"),
        "the runless experiment still renders its specification: {without_run}"
    );
    assert!(
        !without_run.contains("exploration.experiment-record"),
        "an empty kind leaves no block, markers, or placeholder: {without_run}"
    );

    Ok(())
}

#[test]
fn omitted_kinds_are_sorted_and_deduped_across_experiments()
-> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    init(&dir)?;
    // exp-a and exp-c declare intent but have no runs; exp-b has no edges at
    // all, so it omits both kinds and gets no report document.
    let lines = [
        event_line(&kaya_event(
            "entity-1",
            "model.entity.created",
            ("Experiment", "kaya/Experiment/exp-a"),
            ("human", "alice"),
            json!({ "attributes": { "title": "Exp A" } }),
            ("kaya", "0.1.0", "entity-1"),
            &[],
        ))?,
        event_line(&kaya_event(
            "entity-2",
            "model.entity.created",
            ("Experiment", "kaya/Experiment/exp-b"),
            ("human", "alice"),
            json!({ "attributes": { "title": "Exp B" } }),
            ("kaya", "0.1.0", "entity-2"),
            &[],
        ))?,
        event_line(&kaya_event(
            "entity-3",
            "model.entity.created",
            ("Experiment", "kaya/Experiment/exp-c"),
            ("human", "alice"),
            json!({ "attributes": { "title": "Exp C" } }),
            ("kaya", "0.1.0", "entity-3"),
            &[],
        ))?,
        event_line(&kaya_event(
            "entity-4",
            "model.entity.created",
            ("Question", "kaya/Question/q-a"),
            ("human", "alice"),
            json!({ "attributes": { "title": "Q A" } }),
            ("kaya", "0.1.0", "entity-4"),
            &[],
        ))?,
        event_line(&kaya_event(
            "entity-5",
            "model.entity.created",
            ("Question", "kaya/Question/q-c"),
            ("human", "alice"),
            json!({ "attributes": { "title": "Q C" } }),
            ("kaya", "0.1.0", "entity-5"),
            &[],
        ))?,
        event_line(&kaya_event(
            "rel-1",
            "model.relationship.asserted",
            ("Relationship", "kaya/Question/q-a"),
            ("human", "alice"),
            json!({ "relationship": "investigates", "from": "kaya/Question/q-a", "to": "kaya/Experiment/exp-a" }),
            ("kaya", "0.1.0", "rel-1"),
            &[],
        ))?,
        event_line(&kaya_event(
            "rel-2",
            "model.relationship.asserted",
            ("Relationship", "kaya/Question/q-c"),
            ("human", "alice"),
            json!({ "relationship": "investigates", "from": "kaya/Question/q-c", "to": "kaya/Experiment/exp-c" }),
            ("kaya", "0.1.0", "rel-2"),
            &[],
        ))?,
    ];
    write_ledger(&dir, &lines)?;

    let built = assert_success(&run(&dir, &["build", "--allow-uncommitted"])?)?;
    assert_eq!(
        built["data"]["omitted"],
        json!([
            {
                "family": "exploration",
                "kind": "experiment-record",
                "reason": "no-records",
            },
            {
                "family": "exploration",
                "kind": "experiment-specification",
                "reason": "no-records",
            },
            {
                "family": "reuse-handoff",
                "kind": "handoff",
                "reason": "no-records",
            },
            {
                "family": "reuse-handoff",
                "kind": "knowledge-brief",
                "reason": "no-records",
            },
            {
                "family": "reuse-handoff",
                "kind": "reproduction-package",
                "reason": "no-records",
            },
            {
                "family": "reuse-handoff",
                "kind": "technical-reference",
                "reason": "no-records",
            },
            {
                "family": "understanding",
                "kind": "decision-record",
                "reason": "no-records",
            },
            {
                "family": "understanding",
                "kind": "findings-and-analysis",
                "reason": "no-records",
            },
        ]),
        "three experiments yield one sorted, deduplicated pair of omissions: {built}"
    );

    assert!(
        !dir.path()
            .join("docs/research/experiments/kaya-Experiment-exp-b.md")
            .exists(),
        "an experiment with nothing to render gets no report document"
    );

    Ok(())
}

#[test]
fn build_tolerates_a_missing_report_when_corrections_exist()
-> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    init(&dir)?;
    // The correction makes `flag_stale_authored` inspect every compiled
    // document, including the report the edge-less experiment never writes.
    let lines = [
        event_line(&kaya_event(
            "entity-1",
            "model.entity.created",
            ("Experiment", "kaya/Experiment/exp-empty"),
            ("human", "alice"),
            json!({ "attributes": { "title": "Empty Exp" } }),
            ("kaya", "0.1.0", "entity-1"),
            &[],
        ))?,
        event_line(&kaya_event(
            "run-1",
            "experiment.run.completed",
            ("Run", "kaya/Run/run-1"),
            ("tool", "test-runner"),
            json!({ "passed": 1, "failed": 0, "ignored": 0, "total": 1 }),
            ("test-runner", "libtest-json", "target/run.jsonl"),
            &[],
        ))?,
        event_line(&run_correction(
            "correction-1",
            "kaya/Run/run-1",
            "run-1",
            2,
        ))?,
    ];
    write_ledger(&dir, &lines)?;

    let built = assert_success(&run(&dir, &["build", "--allow-uncommitted"])?)?;
    assert_eq!(
        built["data"]["omitted"],
        json!([
            {
                "family": "exploration",
                "kind": "experiment-record",
                "reason": "no-records",
            },
            {
                "family": "exploration",
                "kind": "experiment-specification",
                "reason": "no-records",
            },
            {
                "family": "exploration",
                "kind": "exploration-brief",
                "reason": "no-records",
            },
            {
                "family": "orientation",
                "kind": "project-overview",
                "reason": "no-records",
            },
            {
                "family": "reuse-handoff",
                "kind": "handoff",
                "reason": "no-records",
            },
            {
                "family": "reuse-handoff",
                "kind": "knowledge-brief",
                "reason": "no-records",
            },
            {
                "family": "reuse-handoff",
                "kind": "reproduction-package",
                "reason": "no-records",
            },
            {
                "family": "reuse-handoff",
                "kind": "technical-reference",
                "reason": "no-records",
            },
            {
                "family": "understanding",
                "kind": "decision-record",
                "reason": "no-records",
            },
            {
                "family": "understanding",
                "kind": "findings-and-analysis",
                "reason": "no-records",
            },
        ]),
        "a runless, edgeless experiment omits both kinds: {built}"
    );
    assert!(
        !dir.path()
            .join("docs/research/experiments/kaya-Experiment-exp-empty.md")
            .exists(),
        "no document is written when both kinds are omitted"
    );

    Ok(())
}

#[test]
fn ledger_assertions_do_not_create_a_record_block_for_a_runless_experiment()
-> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    init(&dir)?;
    // The assertion cites evidence unrelated to this experiment: only
    // declared intent renders, and the record kind stays omitted.
    let lines = [
        event_line(&kaya_event(
            "entity-1",
            "model.entity.created",
            ("Experiment", "kaya/Experiment/exp-one"),
            ("human", "alice"),
            json!({ "attributes": { "title": "Exp One" } }),
            ("kaya", "0.1.0", "entity-1"),
            &[],
        ))?,
        event_line(&kaya_event(
            "entity-2",
            "model.entity.created",
            ("Question", "kaya/Question/q-one"),
            ("human", "alice"),
            json!({ "attributes": { "title": "Q One" } }),
            ("kaya", "0.1.0", "entity-2"),
            &[],
        ))?,
        event_line(&kaya_event(
            "rel-1",
            "model.relationship.asserted",
            ("Relationship", "kaya/Question/q-one"),
            ("human", "alice"),
            json!({ "relationship": "investigates", "from": "kaya/Question/q-one", "to": "kaya/Experiment/exp-one" }),
            ("kaya", "0.1.0", "rel-1"),
            &[],
        ))?,
        event_line(&kaya_event(
            "assertion-1",
            "promotion.assertion.recorded",
            ("assertion", "assertion-1"),
            ("human", "alice"),
            json!({ "text": "the model holds", "status": "proposed", "event_ids": &["evt-unrelated"], "machine_proposed": false }),
            ("kaya", "0.1.0", "assertion-1"),
            &[],
        ))?,
    ];
    write_ledger(&dir, &lines)?;

    let built = assert_success(&run(&dir, &["build", "--allow-uncommitted"])?)?;
    let report = fs::read_to_string(
        dir.path()
            .join("docs/research/experiments/kaya-Experiment-exp-one.md"),
    )?;
    assert!(
        report.contains("<!-- kaya:begin generated:exploration.experiment-specification -->"),
        "declared intent still renders: {report}"
    );
    assert!(
        !report.contains("exploration.experiment-record"),
        "a ledger-global assertion must not materialize a record block: {report}"
    );
    assert!(
        !report.contains("## Interpretations"),
        "no interpretation section survives without observed execution: {report}"
    );
    assert_eq!(
        built["data"]["omitted"],
        json!([
            {
                "family": "exploration",
                "kind": "experiment-record",
                "reason": "no-records",
            },
            {
                "family": "reuse-handoff",
                "kind": "handoff",
                "reason": "no-records",
            },
            {
                "family": "reuse-handoff",
                "kind": "knowledge-brief",
                "reason": "no-records",
            },
            {
                "family": "reuse-handoff",
                "kind": "reproduction-package",
                "reason": "no-records",
            },
            {
                "family": "reuse-handoff",
                "kind": "technical-reference",
                "reason": "no-records",
            },
            {
                "family": "understanding",
                "kind": "decision-record",
                "reason": "no-records",
            },
            {
                "family": "understanding",
                "kind": "findings-and-analysis",
                "reason": "no-records",
            },
        ]),
        "the record kind is omitted even though an assertion exists: {built}"
    );

    Ok(())
}

#[test]
fn build_expect_digest_pins_the_ledger() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    init(&dir)?;
    write_wai_design(&dir, "x.md")?;
    assert_success(&import_wai(&dir)?)?;

    let built = assert_success(&run(&dir, &["build", "--allow-uncommitted"])?)?;
    let digest = built["data"]["ledger_digest"]
        .as_str()
        .ok_or("build reports its ledger digest")?
        .to_owned();

    let pinned = assert_success(&run(&dir, &["build", "--expect-digest", digest.as_str()])?)?;
    assert_eq!(pinned["data"]["ledger_digest"], json!(digest));
    assert!(
        pinned["data"]["unchanged"]
            .as_array()
            .ok_or("unchanged is a list")?
            .iter()
            .any(|name| name == "orientation.research-map"),
        "the pinned rebuild leaves the research map alone"
    );

    let bogus = "0".repeat(64);
    let rejected = assert_failure(&run(&dir, &["build", "--expect-digest", bogus.as_str()])?)?;
    assert_eq!(
        rejected["error"]["label"],
        json!("kaya.ledger.digest_mismatch"),
        "an unpinned ledger is refused, not served"
    );

    Ok(())
}

#[test]
fn build_flags_authored_citations_superseded_by_a_correction()
-> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    init(&dir)?;
    let authored = "# Notes\n\n\
        <!-- kaya:authored -->\n\
        The run was fast.\n\
        <!-- kaya:cites run-1 -->\n\
        <!-- kaya:end authored -->\n";
    fs::create_dir_all(dir.path().join("docs/research"))?;
    fs::write(dir.path().join(INDEX), authored)?;

    let run_line = event_line(&kaya_event(
        "run-1",
        "experiment.run.completed",
        ("Run", "kaya/Run/run-1"),
        ("tool", "test-runner"),
        json!({ "passed": 1, "failed": 0, "ignored": 0, "total": 1 }),
        ("test-runner", "libtest-json", "target/run.jsonl"),
        &[],
    ))?;
    let correction = event_line(&run_correction(
        "correction-1",
        "kaya/Run/run-1",
        "run-1",
        2,
    ))?;
    write_ledger(&dir, &[run_line, correction])?;

    let built = assert_success(&run(&dir, &["build", "--allow-uncommitted"])?)?;
    assert_eq!(
        built["data"]["stale"],
        json!([{ "block": "authored-1", "evidence": ["run-1"] }]),
        "the correction moved evidence cited by authored prose"
    );

    let after = fs::read_to_string(dir.path().join(INDEX))?;
    assert!(
        after.starts_with(authored),
        "authored bytes are never rewritten: {after}"
    );
    assert!(
        after.contains("_1 nodes from 2 events._"),
        "the summary counts rendered nodes and all ledger events: {after}"
    );

    Ok(())
}

#[test]
fn build_refuses_an_in_place_edit_of_committed_ledger_history()
-> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    init(&dir)?;
    let first = event_line(&kaya_event(
        "run-1",
        "experiment.run.completed",
        ("Run", "kaya/Run/run-1"),
        ("tool", "test-runner"),
        json!({ "passed": 1, "failed": 0, "ignored": 0, "total": 1 }),
        ("test-runner", "libtest-json", "target/run.jsonl"),
        &[],
    ))?;
    write_ledger(&dir, &[first])?;
    commit_ledger(&dir)?;

    let path = dir.path().join(LEDGER);
    let committed = fs::read_to_string(&path)?;
    fs::write(&path, committed.replacen("\"run-1\"", "\"run-edited\"", 1))?;

    let envelope = assert_failure(&run(&dir, &["build", "--allow-uncommitted"])?)?;
    assert_eq!(
        envelope["error"]["label"],
        json!("kaya.ledger.uncommitted_history"),
        "rewritten committed bytes are never served, even with --allow-uncommitted"
    );
    let message = envelope["error"]["message"]
        .as_str()
        .ok_or("error envelopes carry a message")?;
    assert!(
        message.contains("line 1"),
        "the refusal names the first unverified line: {message}"
    );

    Ok(())
}

#[test]
fn build_accepts_committed_ledger_growth_with_complete_lines()
-> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    init(&dir)?;
    let first = event_line(&kaya_event(
        "run-1",
        "experiment.run.completed",
        ("Run", "kaya/Run/run-1"),
        ("tool", "test-runner"),
        json!({ "passed": 1, "failed": 0, "ignored": 0, "total": 1 }),
        ("test-runner", "libtest-json", "target/run.jsonl"),
        &[],
    ))?;
    write_ledger(&dir, std::slice::from_ref(&first))?;
    commit_ledger(&dir)?;

    let second = event_line(&kaya_event(
        "run-2",
        "experiment.run.completed",
        ("Run", "kaya/Run/run-2"),
        ("tool", "test-runner"),
        json!({ "passed": 2, "failed": 0, "ignored": 0, "total": 2 }),
        ("test-runner", "libtest-json", "target/run.jsonl"),
        &[],
    ))?;
    write_ledger(&dir, &[first, second])?;

    let built = assert_success(&run(&dir, &["build"])?)?;
    assert!(
        built["data"]["recomputed"]
            .as_array()
            .ok_or("recomputed is a list")?
            .iter()
            .any(|name| name == "orientation.research-map"),
        "a complete committed-growth suffix is verified and built: {built}"
    );

    Ok(())
}

#[test]
fn build_accepts_an_untracked_ledger_only_when_allowed_or_pinned()
-> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    init(&dir)?;
    write_ledger(
        &dir,
        &[event_line(&kaya_event(
            "run-1",
            "experiment.run.completed",
            ("Run", "kaya/Run/run-1"),
            ("tool", "test-runner"),
            json!({ "passed": 1, "failed": 0, "ignored": 0, "total": 1 }),
            ("test-runner", "libtest-json", "target/run.jsonl"),
            &[],
        ))?],
    )?;

    let refused = assert_failure(&run(&dir, &["build"])?)?;
    assert_eq!(
        refused["error"]["label"],
        json!("kaya.ledger.uncommitted_history")
    );
    let message = refused["error"]["message"]
        .as_str()
        .ok_or("error envelopes carry a message")?;
    assert!(
        message.contains("--expect-digest") && message.contains("--allow-uncommitted"),
        "the refusal explains how to pin or accept the ledger: {message}"
    );

    let built = assert_success(&run(&dir, &["build", "--allow-uncommitted"])?)?;
    assert_eq!(built["data"]["pending_proposals"], json!(0));

    Ok(())
}

#[test]
fn build_writes_reference_documents_and_leaves_the_ledger_unchanged()
-> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    init(&dir)?;
    let handoff_path = ".wai/projects/kaya/handoffs/h.md";
    write_ledger(
        &dir,
        &[event_line(&kaya_event(
            "artifact-1",
            "capture.artifact.observed",
            ("Artifact", "kaya/Artifact/handoffs-h"),
            ("tool", "wai"),
            json!({ "kind": "handoffs", "path": handoff_path }),
            ("wai", "2026.10.10", handoff_path),
            &[handoff_path],
        ))?],
    )?;

    let ledger = dir.path().join(LEDGER);
    let bytes_before = fs::read(&ledger)?;
    let events_before = ledger_lines(&dir)?.len();

    let built = assert_success(&run(&dir, &["build", "--allow-uncommitted"])?)?;

    let recomputed = built["data"]["recomputed"]
        .as_array()
        .ok_or("recomputed is a list")?;
    assert!(
        recomputed
            .iter()
            .any(|name| name == "reuse-handoff.handoff"),
        "the handoff document reports its reuse block: {recomputed:?}"
    );
    assert_eq!(
        built["data"]["omitted"],
        json!([
            {
                "family": "exploration",
                "kind": "exploration-brief",
                "reason": "no-records",
            },
            {
                "family": "orientation",
                "kind": "project-overview",
                "reason": "no-records",
            },
            {
                "family": "reuse-handoff",
                "kind": "knowledge-brief",
                "reason": "no-records",
            },
            {
                "family": "reuse-handoff",
                "kind": "reproduction-package",
                "reason": "no-records",
            },
            {
                "family": "reuse-handoff",
                "kind": "technical-reference",
                "reason": "no-records",
            },
            {
                "family": "understanding",
                "kind": "decision-record",
                "reason": "no-records",
            },
            {
                "family": "understanding",
                "kind": "findings-and-analysis",
                "reason": "no-records",
            },
        ]),
        "no Source nodes means the reproduction package is omitted: {built}"
    );

    let handoff = fs::read_to_string(dir.path().join("docs/research/handoff.md"))?;
    assert!(
        handoff.contains("<!-- kaya:begin generated:reuse-handoff.handoff -->"),
        "the handoff document carries its generated block marker: {handoff}"
    );
    assert!(
        handoff.contains(handoff_path),
        "every handoff row names its wai artifact reference: {handoff}"
    );
    assert!(
        handoff.contains("kaya/Artifact/handoffs-h"),
        "the reference row keeps the source node id: {handoff}"
    );
    assert!(
        !handoff.contains("reuse-handoff.reproduction-package"),
        "an omitted kind leaves no block in the handoff document: {handoff}"
    );
    assert!(
        !dir.path()
            .join("docs/research/reproduction-package.md")
            .exists(),
        "an omitted kind gets no document of its own"
    );

    let bytes_after = fs::read(&ledger)?;
    assert_eq!(
        bytes_after, bytes_before,
        "a reuse document copies no payload into the ledger"
    );
    assert_eq!(
        ledger_lines(&dir)?.len(),
        events_before,
        "a reuse document creates no ledger entity"
    );

    Ok(())
}

#[test]
fn build_refuses_a_legacy_block_in_a_reuse_document() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    init(&dir)?;
    let handoff_path = ".wai/projects/kaya/handoffs/h.md";
    // A Source row means the reproduction package has something to write:
    // the refusal must happen before that document is created.
    write_ledger(
        &dir,
        &[
            event_line(&kaya_event(
                "source-1",
                "model.entity.created",
                ("Source", "kaya/Source/src-main-rs@9f2c1a"),
                ("human", "alice"),
                json!({ "attributes": { "path": "src/main.rs", "commit": "9f2c1a" } }),
                ("kaya", "0.1.0", "source-1"),
                &[],
            ))?,
            event_line(&kaya_event(
                "artifact-1",
                "capture.artifact.observed",
                ("Artifact", "kaya/Artifact/handoffs-h"),
                ("tool", "wai"),
                json!({ "kind": "handoffs", "path": handoff_path }),
                ("wai", "2026.10.10", handoff_path),
                &[handoff_path],
            ))?,
        ],
    )?;

    let seeded = "\
# Handoffs

<!-- kaya:begin generated:experiment-report -->
## Runs

- kaya/Run/run-1
<!-- kaya:end generated:experiment-report -->
";
    let document = dir.path().join("docs/research/handoff.md");
    fs::create_dir_all(document.parent().ok_or("document dir")?)?;
    fs::write(&document, seeded)?;

    let envelope = assert_failure(&run(&dir, &["build", "--allow-uncommitted"])?)?;
    assert_eq!(
        envelope["error"]["label"],
        json!("kaya.documents.legacy_block_refused"),
        "a legacy block in a reuse document is refused by the vocabulary gate"
    );
    let message = envelope["error"]["message"]
        .as_str()
        .ok_or("error envelopes carry a message")?;
    assert!(
        message.contains("experiment-report"),
        "the refusal names the offending block: {message}"
    );
    assert_eq!(
        fs::read_to_string(&document)?,
        seeded,
        "a refused document keeps its bytes untouched"
    );
    assert!(
        !dir.path()
            .join("docs/research/reproduction-package.md")
            .exists(),
        "the reproduction package is not written before the refusal"
    );

    Ok(())
}

#[test]
fn status_counts_pending_proposals() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    init(&dir)?;
    record_assertion(&dir, "assertion-1", "the model holds", &["evt-1"])?;

    let status = assert_success(&run(&dir, &["status"])?)?;
    assert_eq!(status["envelope_kind"], json!("status"));
    assert_eq!(status["data"]["events"], json!(1));
    assert_eq!(
        status["data"]["pending_proposals"],
        json!(1),
        "one proposed assertion awaits a human"
    );

    Ok(())
}

/// Over-budget generation is ranked/capped at the point of use, never surfaced
/// whole (pending_proposals_bounded).
#[test]
fn status_caps_pending_proposals_at_the_budget() -> Result<(), Box<dyn std::error::Error>> {
    let budget = kaya::promotion::PROPOSAL_BUDGET;

    let dir = tempfile::tempdir()?;
    init(&dir)?;
    // write_ledger replaces the file, so all assertion lines are written in
    // one batch instead of one overwriting call at a time.
    let mut lines: Vec<String> = Vec::new();
    for i in 1..=(budget + 1) {
        lines.push(event_line(&kaya_event(&format!("assertion-{i}"), "promotion.assertion.recorded", ("assertion", &format!("assertion-{i}")), ("human", "alice"), json!({ "text": "the model holds", "status": "proposed", "event_ids": &["evt"], "machine_proposed": false }), ("kaya", "0.1.0", &format!("assertion-{i}")), &[]))?);
    }
    write_ledger(&dir, &lines)?;

    let status = assert_success(&run(&dir, &["status"])?)?;
    assert_eq!(
        status["data"]["pending_proposals"],
        json!(budget),
        "status surfaces at most the proposal budget, not every proposal"
    );

    Ok(())
}

#[test]
fn promote_then_challenge_records_human_events() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    init(&dir)?;
    record_assertion(&dir, "assertion-1", "the model holds", &["evt-1"])?;

    let promoted = assert_success(&promote(&dir, "assertion-1", "alice")?)?;
    assert_eq!(promoted["envelope_kind"], json!("promote"));
    assert_eq!(
        promoted["data"]["event"]["type"],
        json!("promotion.conclusion.established")
    );
    assert_eq!(promoted["data"]["event"]["actor"]["type"], json!("human"));
    assert_eq!(
        promoted["data"]["event"]["data"]["assertion"],
        json!("assertion-1")
    );
    assert_eq!(ledger_lines(&dir)?.len(), 2, "approval is one new event");

    let status = assert_success(&run(&dir, &["status"])?)?;
    assert_eq!(status["data"]["pending_proposals"], json!(0));

    let challenged = assert_success(&challenge(&dir, "assertion-1", &["evt-2", "evt-3"], "bob")?)?;
    assert_eq!(challenged["envelope_kind"], json!("challenge"));
    assert_eq!(
        challenged["data"]["event"]["type"],
        json!("promotion.conclusion.challenged")
    );
    assert_eq!(
        challenged["data"]["event"]["data"]["counter_event_ids"],
        json!(["evt-2", "evt-3"])
    );
    assert_eq!(ledger_lines(&dir)?.len(), 3, "challenge is one new event");

    Ok(())
}

#[test]
fn promote_without_a_recorded_assertion_is_a_promotion_refusal()
-> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    init(&dir)?;

    let envelope = assert_failure(&promote(&dir, "assertion-missing", "alice")?)?;
    let label = envelope["error"]["label"]
        .as_str()
        .ok_or("error envelopes carry a label")?;
    assert!(
        label.starts_with("kaya.promotion."),
        "the refusal carries the promotion label: {label}"
    );
    assert_eq!(label, "kaya.promotion.unknown_assertion");
    assert!(
        ledger_lines(&dir)?.is_empty(),
        "a refused promotion appends nothing"
    );

    Ok(())
}

#[test]
fn challenge_of_an_unestablished_conclusion_is_a_promotion_refusal()
-> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    init(&dir)?;
    record_assertion(&dir, "assertion-1", "the model holds", &["evt-1"])?;

    let envelope = assert_failure(&challenge(&dir, "assertion-1", &["evt-2"], "bob")?)?;
    assert_eq!(
        envelope["error"]["label"],
        json!("kaya.promotion.challenge_target")
    );
    assert_eq!(
        ledger_lines(&dir)?.len(),
        1,
        "a refused challenge appends nothing"
    );

    Ok(())
}

/// `data.pages` names each published page, either as a bare name or as a page
/// object; both shapes carry the same vocabularies.
fn published_page_names(pages: &Value) -> Result<Vec<String>, Box<dyn std::error::Error>> {
    Ok(pages
        .as_array()
        .ok_or("publish reports its pages as a list")?
        .iter()
        .map(|page| {
            page.as_str()
                .or_else(|| page.get("name").and_then(Value::as_str))
                .unwrap_or_else(|| panic!("each published page names itself: {page}"))
                .to_owned()
        })
        .collect())
}

/// The `kaya/...` node ids a rendered publication block cites, sorted and
/// deduplicated so they compare as a set.
fn block_source_ids(page: &str, block: &str) -> Vec<String> {
    let begin = format!("kaya:begin generated:{block}");
    let end = format!("kaya:end generated:{block}");
    let start = page
        .find(&begin)
        .unwrap_or_else(|| panic!("the page carries the {block} block: {page}"));
    let stop = start
        + page[start..]
            .find(&end)
            .unwrap_or_else(|| panic!("the {block} block is closed: {page}"));
    let body = &page[start..stop];
    source_ids(body)
}

/// The `kaya/...` node ids named in `text`, sorted and deduplicated.
///
/// `@` stays inside the token so a Source reference keeps its `@commit`
/// suffix: `kaya/Source/src-main-rs@9f2c1a` is one id, never the bare path.
fn source_ids(text: &str) -> Vec<String> {
    let mut ids: Vec<String> = text
        .split(|c: char| !(c.is_ascii_alphanumeric() || matches!(c, '/' | '-' | '_' | '.' | '@')))
        .filter(|token| token.starts_with("kaya/"))
        .map(str::to_owned)
        .collect();
    ids.sort();
    ids.dedup();
    ids
}

/// The `### <kind>` sections of a rendered product block body, in page order.
///
/// A rendered document may carry its own `###` subheadings, so only a heading
/// naming one of `kinds` starts a new section; every other line stays content.
fn product_sections(body: &str, kinds: &[&str]) -> Vec<(String, String)> {
    let mut sections: Vec<(String, String)> = Vec::new();
    for line in body.lines() {
        if let Some(heading) = line.strip_prefix("### ") {
            let heading = heading.trim();
            if kinds.contains(&heading) {
                sections.push((heading.to_owned(), String::new()));
                continue;
            }
        }
        if let Some((_, buffer)) = sections.last_mut() {
            buffer.push_str(line);
            buffer.push('\n');
        }
    }
    sections
}

fn event_ids(document: &Value) -> Result<Vec<String>, Box<dyn std::error::Error>> {
    let mut ids: Vec<String> = Vec::new();
    for id in document["event_ids"]
        .as_array()
        .ok_or("each document lists its event ids")?
    {
        ids.push(
            id.as_str()
                .ok_or("every exported event id is a string")?
                .to_owned(),
        );
    }
    Ok(ids)
}

fn exported_kinds<'a>(documents: &'a [Value]) -> Result<Vec<&'a str>, Box<dyn std::error::Error>> {
    let mut kinds: Vec<&'a str> = Vec::new();
    for document in documents {
        kinds.push(
            document["kind"]
                .as_str()
                .ok_or("each document names its kind")?,
        );
    }
    Ok(kinds)
}

fn product_page(public: &Path, name: &str) -> String {
    match fs::read_to_string(public.join(format!("{name}.md"))) {
        Ok(page) => page,
        Err(error) => panic!("the {name} page is written: {error}"),
    }
}

#[test]
fn build_writes_overview_and_publish_uses_it() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    init(&dir)?;
    // One Question investigated by one Experiment: the seeded edge makes
    // `build` render the research map, and the Question backs the project
    // overview. A run and its captured artifact exist but must never enter
    // the overview.
    write_ledger(
        &dir,
        &[
            event_line(&kaya_event(
                "event-question",
                "model.entity.created",
                ("Question", "kaya/Question/q-one"),
                ("human", "alice"),
                json!({ "attributes": { "title": "Q One" } }),
                ("kaya", "0.1.0", "event-question"),
                &[],
            ))?,
            event_line(&kaya_event(
                "event-experiment",
                "model.entity.created",
                ("Experiment", "kaya/Experiment/exp-one"),
                ("human", "alice"),
                json!({ "attributes": { "title": "Exp One" } }),
                ("kaya", "0.1.0", "event-experiment"),
                &[],
            ))?,
            event_line(&kaya_event(
                "event-relationship",
                "model.relationship.asserted",
                ("Relationship", "kaya/Question/q-one"),
                ("human", "alice"),
                json!({ "relationship": "investigates", "from": "kaya/Question/q-one", "to": "kaya/Experiment/exp-one" }),
                ("kaya", "0.1.0", "event-relationship"),
                &[],
            ))?,
            event_line(&kaya_event(
                "run-1",
                "experiment.run.completed",
                ("Run", "kaya/Run/run-1"),
                ("tool", "test-runner"),
                json!({ "passed": 3, "failed": 0, "ignored": 0, "total": 3 }),
                ("test-runner", "libtest-json", "target/run.jsonl"),
                &[],
            ))?,
            event_line(&kaya_event(
                "artifact-1",
                "capture.artifact.observed",
                ("Artifact", "kaya/Artifact/run-jsonl"),
                ("tool", "wai"),
                json!({ "kind": "reports", "path": "target/run.jsonl" }),
                ("wai", "2026.10.10", "target/run.jsonl"),
                &["target/run.jsonl"],
            ))?,
        ],
    )?;

    let built = assert_success(&run(&dir, &["build", "--allow-uncommitted"])?)?;
    let recomputed = built["data"]["recomputed"]
        .as_array()
        .ok_or("recomputed is a list")?;
    for name in ["orientation.research-map", "orientation.project-overview"] {
        assert!(
            recomputed.iter().any(|candidate| candidate == name),
            "build compiles the {name} block: {recomputed:?}"
        );
    }

    let overview = fs::read_to_string(dir.path().join("docs/research/overview.md"))?;
    let overview_body = generated_block_body(&overview, "orientation.project-overview");
    assert!(
        overview_body.contains("### Questions"),
        "the overview renders its Questions section: {overview_body}"
    );
    assert!(
        overview_body.contains("- kaya/Question/q-one — Q One"),
        "the overview renders the recorded question: {overview_body}"
    );
    for forbidden in [
        "kaya/Run/run-1",
        "### Runs",
        "kaya/Artifact/run-jsonl",
        "target/run.jsonl",
        "### Artifacts",
    ] {
        assert!(
            !overview_body.contains(forbidden),
            "run and artifact rows stay out of the overview ({forbidden}): {overview_body}"
        );
    }

    let sources = built["data"]["sources"]
        .as_object()
        .ok_or("build exposes the merged source map")?;
    assert_eq!(
        sources["orientation.project-overview"],
        json!(["kaya/Question/q-one"]),
        "the overview source map names exactly the rendered question: {sources:?}"
    );
    let omitted = built["data"]["omitted"]
        .as_array()
        .ok_or("omitted is a list")?;
    assert!(
        !omitted.iter().any(|entry| {
            entry["family"] == json!("orientation") && entry["kind"] == json!("project-overview")
        }),
        "a question backs the overview, so the kind is not omitted: {omitted:?}"
    );

    let index = fs::read_to_string(dir.path().join(INDEX))?;
    let map_row = index
        .lines()
        .find(|line| line.contains("-[investigates]->"))
        .ok_or("the research map renders the seeded edge")?
        .to_owned();

    let ledger = dir.path().join(LEDGER);
    let bytes_before = fs::read(&ledger)?;
    let lines_before = ledger_lines(&dir)?.len();

    let published = assert_success(&run(&dir, &["publish"])?)?;
    assert_eq!(published["envelope_kind"], json!("publish"));
    assert_eq!(
        published["data"]["out"],
        json!("docs/public"),
        "publish defaults to docs/public: {published}"
    );
    // The question backs the project overview, the research map, and the
    // exploration brief, so the products admitting any of those emit; the
    // understanding, reuse, and experiment products have no compiled
    // document and are reported omitted.
    assert_eq!(
        published["data"]["omitted"],
        json!([
            { "tier": "collection", "name": "api-catalogue", "reason": "no-backing-document" },
            { "tier": "product", "name": "concept", "reason": "no-backing-document" },
            { "tier": "product", "name": "example", "reason": "no-backing-document" },
            { "tier": "collection", "name": "example-gallery", "reason": "no-backing-document" },
            { "tier": "product", "name": "faq", "reason": "no-backing-document" },
            { "tier": "product", "name": "how-to", "reason": "no-backing-document" },
            { "tier": "product", "name": "troubleshooting", "reason": "no-backing-document" },
        ]),
        "every declared product without an admissible compiled document is omitted, sorted by name: {published}"
    );
    let pages = published_page_names(&published["data"]["pages"])?;
    assert_eq!(
        pages,
        [
            "architecture-design",
            "developer-guide",
            "getting-started",
            "glossary",
            "knowledge-index",
            "overview",
            "project-site",
            "reference",
            "release-migration",
            "status-compatibility",
            "topic-map",
            "tutorial",
        ],
        "the declared packages, every backed product, and the render-now collections get a page, sorted by name: {pages:?}"
    );

    let overview_page = fs::read_to_string(dir.path().join("docs/public/overview.md"))?;
    assert!(
        overview_page.contains("generated:publication.product.overview"),
        "the overview page carries its generated block: {overview_page}"
    );
    // The project overview body is rendered once, on the first page that admits
    // it in page order; the overview product cross-references that page.
    assert!(
        overview_page
            .contains("See [getting-started](getting-started.md#orientationproject-overview)."),
        "the overview page cross-references the page that renders the shared body: {overview_page}"
    );
    assert!(
        !overview_page.contains("- kaya/Question/q-one — Q One"),
        "the shared overview body is not rendered twice: {overview_page}"
    );
    let getting_started = fs::read_to_string(dir.path().join("docs/public/getting-started.md"))?;
    assert!(
        getting_started.contains("generated:publication.product.getting-started"),
        "the getting-started page carries its generated block: {getting_started}"
    );
    assert!(
        getting_started.contains("- kaya/Question/q-one — Q One"),
        "the project overview body is rendered on the first page that admits it: {getting_started}"
    );

    let reference = fs::read_to_string(dir.path().join("docs/public/reference.md"))?;
    assert!(
        reference.contains("generated:publication.product.reference"),
        "the reference page carries its generated block: {reference}"
    );
    // architecture-design sorts first among the pages admitting the research
    // map, so it renders the body; reference cross-references it.
    let architecture = fs::read_to_string(dir.path().join("docs/public/architecture-design.md"))?;
    assert!(
        architecture.contains(&map_row),
        "the architecture-design page carries the research map body row {map_row:?}: {architecture}"
    );
    let cross_reference =
        "See [architecture-design](architecture-design.md#orientationresearch-map).";
    assert!(
        reference.contains(cross_reference),
        "the reference page cross-references the page that renders the shared research map: {reference}"
    );

    let package = fs::read_to_string(dir.path().join("docs/public/project-site.md"))?;
    assert!(
        package.contains("generated:publication.package.project-site"),
        "the package page carries its generated block: {package}"
    );
    assert!(
        package.contains("[overview](overview.md)"),
        "the package links the emitted overview: {package}"
    );
    assert!(
        package.contains("[reference](reference.md)"),
        "an emitted product is linked from the package: {package}"
    );
    assert!(
        !package.contains("overview — unavailable"),
        "the backed overview is linked, never named unavailable: {package}"
    );

    // The developer-guide package names all six members in declaration order;
    // only getting-started is backed here, so the other five stay unavailable
    // markers instead of links to pages publish never wrote.
    let developer_guide = fs::read_to_string(dir.path().join("docs/public/developer-guide.md"))?;
    assert_eq!(
        generated_block_body(&developer_guide, "publication.package.developer-guide")
            .trim_start_matches('\n'),
        concat!(
            "## Developer-guide\n\n",
            "- [getting-started](getting-started.md)\n",
            "- how-to — unavailable\n",
            "- concept — unavailable\n",
            "- example — unavailable\n",
            "- troubleshooting — unavailable\n",
            "- faq — unavailable\n",
        ),
        "the package block lists six members in declaration order, linking the emitted one: {developer_guide}"
    );

    let export: Value = serde_json::from_str(&fs::read_to_string(
        dir.path().join("docs/public/publication.json"),
    )?)?;
    let collections = export["collections"]
        .as_array()
        .ok_or("the export lists collections")?;
    assert_eq!(
        collections,
        &[
            json!({ "emitted": false, "name": "api-catalogue", "reason": "no-backing-document" }),
            json!({ "emitted": false, "name": "example-gallery", "reason": "no-backing-document" }),
            json!({ "emitted": true, "name": "glossary" }),
            json!({ "emitted": true, "name": "knowledge-index" }),
            json!({ "emitted": true, "name": "topic-map" }),
        ],
        "the export mirrors the pages: producer-backed collections without rows are omitted with the reason, the rest emitted: {export}"
    );
    let products = export["products"]
        .as_array()
        .ok_or("the export lists products")?;
    let overview_entry = products
        .iter()
        .find(|product| product["name"] == json!("overview"))
        .ok_or("the export names the emitted overview product")?;
    let overview_documents = overview_entry["documents"]
        .as_array()
        .ok_or("the overview product lists its documents")?;
    let overview_document = overview_documents
        .iter()
        .find(|document| document["kind"] == json!("orientation.project-overview"))
        .ok_or("the export names the project overview document under the overview product")?;
    assert_eq!(
        overview_document["event_ids"],
        json!(["kaya/Question/q-one"]),
        "the exported overview attributes the rendered question: {export}"
    );
    let reference_entry = products
        .iter()
        .find(|product| product["name"] == json!("reference"))
        .ok_or("the export names the emitted reference product")?;
    let documents = reference_entry["documents"]
        .as_array()
        .ok_or("the reference product lists its documents")?;
    let map = documents
        .iter()
        .find(|document| document["kind"] == json!("orientation.research-map"))
        .ok_or("the export names the research map document")?;
    let mut exported_ids: Vec<String> = Vec::new();
    for id in map["event_ids"]
        .as_array()
        .ok_or("the document lists its event ids")?
    {
        exported_ids.push(
            id.as_str()
                .ok_or("every exported event id is a string")?
                .to_owned(),
        );
    }
    exported_ids.sort();
    exported_ids.dedup();

    let page_ids = block_source_ids(&architecture, "publication.product.architecture-design");
    assert_eq!(
        exported_ids, page_ids,
        "both formats trace to the same source ids: {export}"
    );
    for id in ["kaya/Question/q-one", "kaya/Experiment/exp-one"] {
        assert!(
            exported_ids.iter().any(|candidate| candidate == id),
            "the research map attribution keeps {id}: {exported_ids:?}"
        );
    }

    for (page, block, text) in [
        (
            "reference",
            "publication.product.reference",
            reference.as_str(),
        ),
        (
            "project-site",
            "publication.package.project-site",
            package.as_str(),
        ),
    ] {
        assert_eq!(
            text.matches(&format!("kaya:begin generated:{block}"))
                .count(),
            1,
            "the {page} page carries exactly one begin marker for {block}: {text}"
        );
        assert_eq!(
            text.matches(&format!("kaya:end generated:{block}")).count(),
            1,
            "the {page} page closes its {block} block exactly once: {text}"
        );
    }

    let recomputed = published["data"]["recomputed"]
        .as_array()
        .ok_or("publish reports the recomputed blocks")?;
    for name in [
        "publication.product.getting-started",
        "publication.product.overview",
        "publication.product.reference",
        "publication.package.developer-guide",
        "publication.package.project-site",
        "publication.collection.glossary",
        "publication.collection.knowledge-index",
        "publication.collection.topic-map",
        "publication.json",
    ] {
        assert!(
            recomputed.iter().any(|entry| entry == name),
            "a fresh publish recomputes {name}: {recomputed:?}"
        );
    }
    let unchanged = published["data"]["unchanged"]
        .as_array()
        .ok_or("publish reports the unchanged blocks")?;
    assert!(
        unchanged.is_empty(),
        "a fresh publish has nothing already current: {published}"
    );

    // The envelope's compiled documents match the export, kind by kind.
    let mut exported_documents: Vec<&Value> = Vec::new();
    for product in products {
        if let Some(documents) = product["documents"].as_array() {
            exported_documents.extend(documents.iter());
        }
    }
    let envelope_documents = published["data"]["documents"]
        .as_array()
        .ok_or("publish reports the compiled documents")?;
    assert!(
        !envelope_documents.is_empty(),
        "the compiled documents are reported: {published}"
    );
    for document in envelope_documents {
        let kind = document["kind"]
            .as_str()
            .ok_or("each compiled document names its kind")?;
        let ids = document["event_ids"]
            .as_array()
            .ok_or("each compiled document lists its event ids")?;
        let exported = exported_documents
            .iter()
            .find(|candidate| candidate["kind"] == json!(kind))
            .unwrap_or_else(|| panic!("the export names compiled document kind {kind}: {export}"));
        assert_eq!(
            ids,
            exported["event_ids"]
                .as_array()
                .ok_or("the exported document lists its event ids")?,
            "the envelope and export agree on the event ids for {kind}"
        );
    }

    // Publishing twice changes no byte and reports the same payload; only the
    // recomputed/unchanged split moves, from all-recomputed to all-unchanged.
    let public = dir.path().join("docs/public");
    let overview_bytes = fs::read(public.join("overview.md"))?;
    let reference_bytes = fs::read(public.join("reference.md"))?;
    let package_bytes = fs::read(public.join("project-site.md"))?;
    let export_bytes = fs::read(public.join("publication.json"))?;

    let second = assert_success(&run(&dir, &["publish"])?)?;
    for key in ["out", "pages", "omitted", "documents"] {
        assert_eq!(
            second["data"][key], published["data"][key],
            "a second publish reports the same {key}: {second}"
        );
    }
    assert_eq!(
        second["data"]["recomputed"],
        json!([]),
        "a second publish recomputes nothing: {second}"
    );
    let unchanged = second["data"]["unchanged"]
        .as_array()
        .ok_or("a second publish reports the unchanged blocks")?;
    for name in [
        "publication.product.getting-started",
        "publication.product.overview",
        "publication.product.reference",
        "publication.package.developer-guide",
        "publication.package.project-site",
        "publication.collection.glossary",
        "publication.collection.knowledge-index",
        "publication.collection.topic-map",
        "publication.json",
    ] {
        assert!(
            unchanged.iter().any(|entry| entry == name),
            "a second publish reports {name} unchanged: {unchanged:?}"
        );
    }
    assert_eq!(
        fs::read(public.join("overview.md"))?,
        overview_bytes,
        "publishing twice leaves the overview page byte-identical"
    );
    assert_eq!(
        fs::read(public.join("reference.md"))?,
        reference_bytes,
        "publishing twice leaves the reference page byte-identical"
    );
    assert_eq!(
        fs::read(public.join("project-site.md"))?,
        package_bytes,
        "publishing twice leaves the package page byte-identical"
    );
    assert_eq!(
        fs::read(public.join("publication.json"))?,
        export_bytes,
        "publishing twice leaves the export byte-identical"
    );

    assert_eq!(
        fs::read(&ledger)?,
        bytes_before,
        "publishing copies no payload into the ledger"
    );
    assert_eq!(
        ledger_lines(&dir)?.len(),
        lines_before,
        "publishing creates no ledger entity"
    );

    Ok(())
}

/// The glossary collection ships as a rendered page: the same seed and build
/// that back the products, then `publish` writes `docs/public/glossary.md`
/// with its `publication.collection.glossary` managed block and lists the
/// page among the published pages, sorted by name.
#[test]
fn publish_renders_glossary_collection_page() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    init(&dir)?;
    write_ledger(
        &dir,
        &[
            event_line(&kaya_event(
                "event-question",
                "model.entity.created",
                ("Question", "kaya/Question/q-one"),
                ("human", "alice"),
                json!({ "attributes": { "title": "Q One" } }),
                ("kaya", "0.1.0", "event-question"),
                &[],
            ))?,
            event_line(&kaya_event(
                "event-experiment",
                "model.entity.created",
                ("Experiment", "kaya/Experiment/exp-one"),
                ("human", "alice"),
                json!({ "attributes": { "title": "Exp One" } }),
                ("kaya", "0.1.0", "event-experiment"),
                &[],
            ))?,
            event_line(&kaya_event(
                "event-relationship",
                "model.relationship.asserted",
                ("Relationship", "kaya/Question/q-one"),
                ("human", "alice"),
                json!({ "relationship": "investigates", "from": "kaya/Question/q-one", "to": "kaya/Experiment/exp-one" }),
                ("kaya", "0.1.0", "event-relationship"),
                &[],
            ))?,
            event_line(&kaya_event(
                "run-1",
                "experiment.run.completed",
                ("Run", "kaya/Run/run-1"),
                ("tool", "test-runner"),
                json!({ "passed": 3, "failed": 0, "ignored": 0, "total": 3 }),
                ("test-runner", "libtest-json", "target/run.jsonl"),
                &[],
            ))?,
            event_line(&kaya_event(
                "artifact-1",
                "capture.artifact.observed",
                ("Artifact", "kaya/Artifact/run-jsonl"),
                ("tool", "wai"),
                json!({ "kind": "reports", "path": "target/run.jsonl" }),
                ("wai", "2026.10.10", "target/run.jsonl"),
                &["target/run.jsonl"],
            ))?,
        ],
    )?;

    assert_success(&run(&dir, &["build", "--allow-uncommitted"])?)?;

    let published = assert_success(&run(&dir, &["publish"])?)?;
    let recomputed = published["data"]["recomputed"]
        .as_array()
        .ok_or("publish reports the recomputed blocks")?;
    assert!(
        recomputed
            .iter()
            .any(|candidate| candidate == "publication.collection.glossary"),
        "publish composes the glossary collection block: {recomputed:?}"
    );
    let pages = published_page_names(&published["data"]["pages"])?;
    assert_eq!(
        pages,
        [
            "architecture-design",
            "developer-guide",
            "getting-started",
            "glossary",
            "knowledge-index",
            "overview",
            "project-site",
            "reference",
            "release-migration",
            "status-compatibility",
            "topic-map",
            "tutorial",
        ],
        "the glossary collection gets a page among the sorted published pages: {pages:?}"
    );

    let glossary = fs::read_to_string(dir.path().join("docs/public/glossary.md"))?;
    assert!(
        !glossary.is_empty(),
        "the glossary page is non-empty: {glossary}"
    );
    assert!(
        glossary.contains("generated:publication.collection.glossary"),
        "the glossary page carries its generated managed block: {glossary}"
    );

    Ok(())
}

/// `publish` declares every product this release ships and reports each one
/// without an admissible compiled document as omitted — with its reason, sorted
/// by name — instead of stubbing a page for it.
#[test]
fn publish_declares_every_product_and_reports_justified_omissions()
-> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    init(&dir)?;
    // A Question backs the project overview, and one committed Source backs the
    // reproduction package; `build` also renders the research map (one isolated
    // Question row). No understanding or experiment document exists, so those
    // products have no backing.
    write_ledger(
        &dir,
        &[
            event_line(&kaya_event(
                "event-question",
                "model.entity.created",
                ("Question", "kaya/Question/q-one"),
                ("human", "alice"),
                json!({ "attributes": { "title": "Q One" } }),
                ("kaya", "0.1.0", "event-question"),
                &[],
            ))?,
            event_line(&kaya_event(
                "event-source",
                "model.entity.created",
                ("Source", "kaya/Source/src-main-rs@9f2c1a"),
                ("human", "alice"),
                json!({ "attributes": { "path": "src/main.rs", "commit": "9f2c1a" } }),
                ("kaya", "0.1.0", "event-source"),
                &[],
            ))?,
        ],
    )?;
    assert_success(&run(&dir, &["build", "--allow-uncommitted"])?)?;

    let published = assert_success(&run(&dir, &["publish"])?)?;
    assert_eq!(
        published["data"]["out"],
        json!("docs/public"),
        "publish defaults to docs/public: {published}"
    );

    let pages = published_page_names(&published["data"]["pages"])?;
    assert_eq!(
        pages,
        [
            "architecture-design",
            "developer-guide",
            "getting-started",
            "glossary",
            "how-to",
            "knowledge-index",
            "overview",
            "project-site",
            "reference",
            "release-migration",
            "status-compatibility",
            "topic-map",
            "tutorial",
        ],
        "the declared packages and every backed product get a page, sorted by name: {pages:?}"
    );

    assert_eq!(
        published["data"]["omitted"],
        json!([
            { "tier": "collection", "name": "api-catalogue", "reason": "no-backing-document" },
            { "tier": "product", "name": "concept", "reason": "no-backing-document" },
            { "tier": "product", "name": "example", "reason": "no-backing-document" },
            { "tier": "collection", "name": "example-gallery", "reason": "no-backing-document" },
            { "tier": "product", "name": "faq", "reason": "no-backing-document" },
            { "tier": "product", "name": "troubleshooting", "reason": "no-backing-document" },
        ]),
        "the omitted products are exactly the declared ones without an admissible document, sorted by name: {published}"
    );

    let public = dir.path().join("docs/public");
    for name in ["concept", "example", "faq", "troubleshooting"] {
        assert!(
            !public.join(format!("{name}.md")).exists(),
            "an omitted product is never stubbed into a page: {name}"
        );
    }
    for name in [
        "developer-guide",
        "getting-started",
        "how-to",
        "overview",
        "project-site",
        "reference",
    ] {
        assert!(
            public.join(format!("{name}.md")).exists(),
            "the emitted {name} page is written"
        );
    }

    // getting-started is the first page admitting both of its documents, so it
    // composes the project overview and the reproduction package in full.
    let getting_started = fs::read_to_string(public.join("getting-started.md"))?;
    let getting_started_block =
        generated_block_body(&getting_started, "publication.product.getting-started");
    for section in [
        "### orientation.project-overview",
        "### reuse-handoff.reproduction-package",
    ] {
        assert!(
            getting_started_block.contains(section),
            "getting-started composes both admitted kinds ({section}): {getting_started}"
        );
    }
    assert!(
        getting_started_block.contains("- kaya/Question/q-one — Q One"),
        "the project overview body is rendered on the first page that admits it: {getting_started}"
    );
    assert!(
        getting_started_block.contains("- kaya/Source/src-main-rs@9f2c1a — src/main.rs@9f2c1a"),
        "the reproduction package body names the committed source: {getting_started}"
    );

    // how-to admits the technical reference and the reproduction package; only
    // the latter exists, and getting-started already owns it, so how-to
    // cross-references it by its generated heading anchor.
    let how_to = fs::read_to_string(public.join("how-to.md"))?;
    assert!(
        how_to.contains(
            "See [getting-started](getting-started.md#reuse-handoffreproduction-package)."
        ),
        "how-to cross-references the page rendering the shared reproduction package: {how_to}"
    );
    assert!(
        !how_to.contains("- kaya/Source/src-main-rs@9f2c1a — src/main.rs@9f2c1a"),
        "the reproduction body is not duplicated on how-to: {how_to}"
    );
    assert!(
        !how_to.contains("### reuse-handoff.technical-reference"),
        "how-to composes no section for a document the ledger never produced: {how_to}"
    );

    let overview = fs::read_to_string(public.join("overview.md"))?;
    assert!(
        overview.contains("See [getting-started](getting-started.md#orientationproject-overview)."),
        "the overview product cross-references the shared body: {overview}"
    );
    assert!(
        !overview.contains("- kaya/Question/q-one — Q One"),
        "the shared body is not duplicated across pages: {overview}"
    );

    // The developer-guide package names all six members in declaration order,
    // linking exactly the two products the compiled documents back.
    let developer_guide = fs::read_to_string(public.join("developer-guide.md"))?;
    assert_eq!(
        generated_block_body(&developer_guide, "publication.package.developer-guide")
            .trim_start_matches('\n'),
        concat!(
            "## Developer-guide\n\n",
            "- [getting-started](getting-started.md)\n",
            "- [how-to](how-to.md)\n",
            "- concept — unavailable\n",
            "- example — unavailable\n",
            "- troubleshooting — unavailable\n",
            "- faq — unavailable\n",
        ),
        "the package block lists six members in declaration order, linking the emitted two: {developer_guide}"
    );

    Ok(())
}

/// A Source carrying a spec attribute compiles the technical-reference block;
/// publish un-omits the api-catalogue. The check side reads the same document
/// list and is verified against the committed dogfood tree in the gates.
#[test]
fn technical_reference_document_feeds_the_api_catalogue() -> Result<(), Box<dyn std::error::Error>>
{
    let dir = tempfile::tempdir()?;
    init(&dir)?;
    write_ledger(
        &dir,
        &[
            event_line(&kaya_event(
                "event-question",
                "model.entity.created",
                ("Question", "kaya/Question/q-one"),
                ("human", "alice"),
                json!({ "attributes": { "title": "Q One" } }),
                ("kaya", "0.1.0", "event-question"),
                &[],
            ))?,
            event_line(&json!({
                "id": "event-spec-source",
                "schema": "kaya.event/v0",
                "type": "model.entity.created",
                "timestamp": "2026-11-16T10:00:00Z",
                "actor": { "type": "human", "name": "alice" },
                "subject": { "type": "Source", "id": "kaya/Source/spec-cache" },
                "data": { "attributes": { "spec": "SPEC-1" } },
                "provenance": { "tool": "kaya", "version": "0.1.0", "reference": "event-spec-source" },
                "artifacts": [],
            }))?,
        ],
    )?;
    assert_success(&run(&dir, &["build", "--allow-uncommitted"])?)?;
    let tech = fs::read_to_string(dir.path().join("docs/research/technical-reference.md"))?;
    assert!(
        tech.contains("- kaya/Source/spec-cache — SPEC-1"),
        "the technical reference carries the spec row: {tech}"
    );

    let published = assert_success(&run(&dir, &["publish"])?)?;
    let pages = published_page_names(&published["data"]["pages"])?;
    assert!(
        pages.contains(&"api-catalogue".to_owned()),
        "a compiled technical reference un-omits the api-catalogue: {pages:?}"
    );
    let catalogue = fs::read_to_string(dir.path().join("docs/public/api-catalogue.md"))?;
    assert!(
        catalogue.contains("- SPEC-1 — kaya/Source/spec-cache"),
        "the catalogue block mirrors the technical reference: {catalogue}"
    );

    Ok(())
}

/// `publish` declares the three remaining reader-question products, and the
/// structured export attributes every rendered document to the same event ids
/// its Markdown section cites; a second publish changes no byte.
#[test]
fn publish_declares_the_remaining_products_and_export_agrees()
-> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    init(&dir)?;
    // A Question backs the project overview and the research map, and one
    // committed Source backs the reproduction package, so each remaining
    // product has at least one admissible compiled document.
    write_ledger(
        &dir,
        &[
            event_line(&kaya_event(
                "event-question",
                "model.entity.created",
                ("Question", "kaya/Question/q-one"),
                ("human", "alice"),
                json!({ "attributes": { "title": "Q One" } }),
                ("kaya", "0.1.0", "event-question"),
                &[],
            ))?,
            event_line(&kaya_event(
                "event-source",
                "model.entity.created",
                ("Source", "kaya/Source/src-main-rs@9f2c1a"),
                ("human", "alice"),
                json!({ "attributes": { "path": "src/main.rs", "commit": "9f2c1a" } }),
                ("kaya", "0.1.0", "event-source"),
                &[],
            ))?,
        ],
    )?;
    assert_success(&run(&dir, &["build", "--allow-uncommitted"])?)?;

    let published = assert_success(&run(&dir, &["publish"])?)?;
    let pages = published_page_names(&published["data"]["pages"])?;
    assert_eq!(
        pages,
        [
            "architecture-design",
            "developer-guide",
            "getting-started",
            "glossary",
            "how-to",
            "knowledge-index",
            "overview",
            "project-site",
            "reference",
            "release-migration",
            "status-compatibility",
            "topic-map",
            "tutorial",
        ],
        "the remaining products emit beside the already-declared ones, sorted by name: {pages:?}"
    );
    assert_eq!(
        published["data"]["omitted"],
        json!([
            { "tier": "collection", "name": "api-catalogue", "reason": "no-backing-document" },
            { "tier": "product", "name": "concept", "reason": "no-backing-document" },
            { "tier": "product", "name": "example", "reason": "no-backing-document" },
            { "tier": "collection", "name": "example-gallery", "reason": "no-backing-document" },
            { "tier": "product", "name": "faq", "reason": "no-backing-document" },
            { "tier": "product", "name": "troubleshooting", "reason": "no-backing-document" },
        ]),
        "every remaining product is backed, so only the unbacked products are omitted: {published}"
    );

    let public = dir.path().join("docs/public");
    let export: Value =
        serde_json::from_str(&fs::read_to_string(public.join("publication.json"))?)?;
    let products = export["products"]
        .as_array()
        .ok_or("the export lists products")?;
    assert_eq!(
        products.len(),
        12,
        "the export names every declared product, emitted or not: {export}"
    );

    let mut attributed: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut rendered: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for product in products {
        let name = product["name"]
            .as_str()
            .ok_or("each product names itself")?;
        let documents = product["documents"]
            .as_array()
            .ok_or("each product lists its documents")?;
        if product["emitted"] == json!(false) {
            assert!(
                documents.is_empty(),
                "an omitted product attributes no document: {product}"
            );
            continue;
        }
        assert!(
            !documents.is_empty(),
            "an emitted product attributes at least one document: {product}"
        );

        let mut exported: BTreeMap<&str, Vec<String>> = BTreeMap::new();
        for document in documents {
            let kind = document["kind"]
                .as_str()
                .ok_or("each document names its kind")?;
            let ids = event_ids(document)?;
            assert!(
                !ids.is_empty(),
                "{name} attributes {kind} to at least one event id"
            );
            let existing = attributed
                .entry(kind.to_owned())
                .or_insert_with(|| ids.clone());
            assert_eq!(
                existing.as_slice(),
                ids.as_slice(),
                "every product composing {kind} attributes the same event ids"
            );
            exported.insert(kind, ids);
        }

        let page = product_page(&public, name);
        let block = format!("publication.product.{name}");
        let exported_kinds = exported_kinds(documents)?;
        let sections = product_sections(&generated_block_body(&page, &block), admission(name));
        let kinds: Vec<String> = sections.iter().map(|(kind, _)| kind.clone()).collect();
        assert_eq!(
            kinds, exported_kinds,
            "the {name} page names exactly the documents the export attributes to it, in declaration order"
        );

        for (kind, section) in sections {
            let ids = source_ids(&section);
            if ids.is_empty() {
                assert!(
                    section.trim_start().starts_with("See ["),
                    "the {name} section for {kind} cross-references the page rendering it: {section}"
                );
                continue;
            }
            // The assertion above establishes every rendered section names an
            // exported document, so this row lookup cannot miss.
            let expected = &exported[kind.as_str()];
            assert_eq!(
                ids.as_slice(),
                expected.as_slice(),
                "the {name} section for {kind} cites exactly its own product's exported event ids"
            );
            assert!(
                rendered.insert(kind.clone(), ids).is_none(),
                "exactly one page renders {kind}, so its facts appear once"
            );
        }
    }

    assert_eq!(
        rendered, attributed,
        "the pages and the export trace every document to the same event ids"
    );
    assert_eq!(
        rendered.keys().cloned().collect::<Vec<_>>(),
        [
            "exploration.exploration-brief",
            "orientation.project-overview",
            "orientation.research-map",
            "reuse-handoff.reproduction-package",
        ],
        "the fixture compiles exactly four documents: {rendered:?}"
    );

    // A second publish from unchanged inputs rewrites nothing: every page and
    // the export keep the bytes the first publish wrote.
    let files: Vec<String> = pages
        .iter()
        .map(|name| format!("{name}.md"))
        .chain(std::iter::once("publication.json".to_owned()))
        .collect();
    let mut before: Vec<Vec<u8>> = Vec::new();
    for file in &files {
        before.push(fs::read(public.join(file))?);
    }

    let second = assert_success(&run(&dir, &["publish"])?)?;
    assert_eq!(
        second["data"]["recomputed"],
        json!([]),
        "a second publish recomputes nothing: {second}"
    );
    assert_eq!(
        second["data"]["pages"], published["data"]["pages"],
        "a second publish reports the same pages: {second}"
    );
    assert_eq!(
        second["data"]["omitted"], published["data"]["omitted"],
        "a second publish reports the same omissions: {second}"
    );
    for (file, bytes) in files.iter().zip(before) {
        assert_eq!(
            fs::read(public.join(file))?,
            bytes,
            "a second publish leaves {file} byte-identical"
        );
    }

    Ok(())
}

/// An omitted product owns only its managed block: a document at that path
/// without the block keeps every byte, while a page whose only content is the
/// block is removed once the product loses its backing document.
#[test]
fn publish_preserves_authored_pages_at_omitted_product_paths()
-> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    init(&dir)?;
    write_ledger(
        &dir,
        &[event_line(&kaya_event(
            "event-question",
            "model.entity.created",
            ("Question", "kaya/Question/q-one"),
            ("human", "alice"),
            json!({ "attributes": { "title": "Q One" } }),
            ("kaya", "0.1.0", "event-question"),
            &[],
        ))?],
    )?;
    assert_success(&run(&dir, &["build", "--allow-uncommitted"])?)?;

    // `how-to` has no compiled document, so publish treats its page as omitted
    // from the first run; the file is authored, not generated, and no publish
    // may touch it.
    let public = dir.path().join("docs/public");
    fs::create_dir_all(&public)?;
    let authored =
        "# Working notes\n\nA human wrote this page; publish owns only its own blocks.\n";
    fs::write(public.join("how-to.md"), authored)?;
    let authored_bytes = fs::read(public.join("how-to.md"))?;

    let first = assert_success(&run(&dir, &["publish"])?)?;
    // Every product admitting the project overview is backed by it, since no
    // other compiled document is present to back them.
    let overview_backed = [
        "getting-started",
        "overview",
        "release-migration",
        "status-compatibility",
    ];
    for name in overview_backed {
        assert!(
            public.join(format!("{name}.md")).exists(),
            "the {name} page backed by the project overview is written: {first}"
        );
    }
    assert_eq!(
        fs::read(public.join("how-to.md"))?,
        authored_bytes,
        "an omitted product leaves a document carrying no managed block byte-identical"
    );

    // The project overview stops compiling, so every product that admitted it
    // is newly omitted; their pages hold nothing but the managed block.
    fs::remove_file(dir.path().join("docs/research/overview.md"))?;
    let second = assert_success(&run(&dir, &["publish"])?)?;
    for name in overview_backed {
        assert!(
            !public.join(format!("{name}.md")).exists(),
            "a newly omitted product removes the page that held only its block: {name}"
        );
    }
    assert_eq!(
        fs::read(public.join("how-to.md"))?,
        authored_bytes,
        "a later publish still leaves the authored page byte-identical"
    );
    assert_eq!(
        second["data"]["pages"]
            .as_array()
            .ok_or("pages is a list")?
            .len(),
        8,
        "only the packages, the research-map-backed architecture-design and reference, the brief-backed tutorial, and the render-now collections remain beside the glossary: {second}"
    );
    assert_eq!(
        second["data"]["omitted"],
        json!([
            { "tier": "collection", "name": "api-catalogue", "reason": "no-backing-document" },
            { "tier": "product", "name": "concept", "reason": "no-backing-document" },
            { "tier": "product", "name": "example", "reason": "no-backing-document" },
            { "tier": "collection", "name": "example-gallery", "reason": "no-backing-document" },
            { "tier": "product", "name": "faq", "reason": "no-backing-document" },
            { "tier": "product", "name": "getting-started", "reason": "no-backing-document" },
            { "tier": "product", "name": "how-to", "reason": "no-backing-document" },
            { "tier": "product", "name": "overview", "reason": "no-backing-document" },
            { "tier": "product", "name": "release-migration", "reason": "no-backing-document" },
            { "tier": "product", "name": "status-compatibility", "reason": "no-backing-document" },
            { "tier": "product", "name": "troubleshooting", "reason": "no-backing-document" },
        ]),
        "the products whose backing document disappeared are reported omitted: {second}"
    );

    Ok(())
}

#[test]
fn unknown_subcommand_returns_the_usage_envelope() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;

    let envelope = assert_failure(&run(&dir, &["frobnicate"])?)?;
    assert_eq!(envelope["error"]["label"], json!("usage"));
    let message = envelope["error"]["message"]
        .as_str()
        .ok_or("error envelopes carry a message")?;
    assert!(
        message.contains("frobnicate"),
        "usage message must name the offending subcommand: {message}"
    );

    Ok(())
}

#[test]
fn build_omits_exploration_brief_without_question_records() -> Result<(), Box<dyn std::error::Error>>
{
    let dir = tempfile::tempdir()?;
    init(&dir)?;
    // A run alone backs no exploration brief: the kind is reported omitted.
    write_ledger(
        &dir,
        &[event_line(&kaya_event(
            "run-1",
            "experiment.run.completed",
            ("Run", "kaya/Run/run-1"),
            ("tool", "test-runner"),
            json!({ "passed": 3, "failed": 0, "ignored": 0, "total": 3 }),
            ("test-runner", "libtest-json", "target/run.jsonl"),
            &[],
        ))?],
    )?;

    let built = assert_success(&run(&dir, &["build", "--allow-uncommitted"])?)?;
    let omitted = built["data"]["omitted"]
        .as_array()
        .ok_or("omitted is a list")?;
    assert!(
        omitted.iter().any(|entry| {
            entry
                == &json!({
                    "family": "exploration",
                    "kind": "exploration-brief",
                    "reason": "no-records",
                })
        }),
        "a ledger without question records omits the exploration brief: {omitted:?}"
    );

    Ok(())
}

#[test]
fn build_renders_exploration_brief_from_question_idea_hypothesis()
-> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    init(&dir)?;
    write_ledger(
        &dir,
        &[
            event_line(&kaya_event(
                "event-question",
                "model.entity.created",
                ("Question", "kaya/Question/q-1"),
                ("human", "alice"),
                json!({ "attributes": { "title": "Q One" } }),
                ("kaya", "0.1.0", "event-question"),
                &[],
            ))?,
            event_line(&kaya_event(
                "event-idea",
                "model.entity.created",
                ("Idea", "kaya/Idea/i-1"),
                ("human", "alice"),
                json!({ "attributes": { "title": "Idea One" } }),
                ("kaya", "0.1.0", "event-idea"),
                &[],
            ))?,
            event_line(&kaya_event(
                "event-hypothesis",
                "model.entity.created",
                ("Hypothesis", "kaya/Hypothesis/h-1"),
                ("human", "alice"),
                json!({ "attributes": { "title": "Hypothesis One" } }),
                ("kaya", "0.1.0", "event-hypothesis"),
                &[],
            ))?,
        ],
    )?;

    let built = assert_success(&run(&dir, &["build", "--allow-uncommitted"])?)?;
    let brief = fs::read_to_string(dir.path().join("docs/research/brief.md"))?;
    let marker = format!("<!-- kaya:begin generated:{BRIEF_BLOCK} -->");
    assert!(
        brief.contains(&marker),
        "the brief carries the generated exploration block marker: {brief}"
    );
    for (section, id) in [
        ("## Question", "kaya/Question/q-1"),
        ("## Idea", "kaya/Idea/i-1"),
        ("## Hypothesis", "kaya/Hypothesis/h-1"),
    ] {
        let start = brief
            .find(section)
            .unwrap_or_else(|| panic!("the brief carries a {section} section: {brief}"));
        assert!(
            brief[start..].contains(id),
            "the {section} section names {id}: {brief}"
        );
    }

    let omitted = built["data"]["omitted"]
        .as_array()
        .ok_or("omitted is a list")?;
    assert!(
        !omitted.iter().any(|entry| {
            entry["family"] == json!("exploration") && entry["kind"] == json!("exploration-brief")
        }),
        "records back the brief, so the kind is never reported omitted: {omitted:?}"
    );

    Ok(())
}

#[test]
fn stale_brief_without_records_is_removed() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    init(&dir)?;
    write_ledger(
        &dir,
        &[event_line(&kaya_event(
            "event-question",
            "model.entity.created",
            ("Question", "kaya/Question/q-1"),
            ("human", "alice"),
            json!({ "attributes": { "title": "Q One" } }),
            ("kaya", "0.1.0", "event-question"),
            &[],
        ))?],
    )?;
    assert_success(&run(&dir, &["build", "--allow-uncommitted"])?)?;
    let brief_path = dir.path().join("docs/research/brief.md");
    assert!(
        brief_path.exists(),
        "the first build renders the exploration brief"
    );

    // write_ledger replaces the file, so the records the brief was built
    // from are gone: the stale brief must be removed, not left behind.
    write_ledger(
        &dir,
        &[event_line(&kaya_event(
            "run-1",
            "experiment.run.completed",
            ("Run", "kaya/Run/run-1"),
            ("tool", "test-runner"),
            json!({ "passed": 3, "failed": 0, "ignored": 0, "total": 3 }),
            ("test-runner", "libtest-json", "target/run.jsonl"),
            &[],
        ))?],
    )?;
    assert_success(&run(&dir, &["build", "--allow-uncommitted"])?)?;
    assert!(
        !brief_path.exists(),
        "a brief without backing records is removed by the rebuild"
    );

    Ok(())
}

#[test]
fn second_identical_build_performs_zero_render_invocations()
-> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    init(&dir)?;
    write_ledger(
        &dir,
        &[
            event_line(&kaya_event(
                "entity-1",
                "model.entity.created",
                ("Question", "kaya/Question/q-1"),
                ("human", "alice"),
                json!({ "attributes": { "title": "Q One" } }),
                ("kaya", "0.1.0", "entity-1"),
                &[],
            ))?,
            event_line(&kaya_event(
                "entity-2",
                "model.entity.created",
                ("Experiment", "kaya/Experiment/e-1"),
                ("human", "alice"),
                json!({ "attributes": { "title": "Exp One" } }),
                ("kaya", "0.1.0", "entity-2"),
                &[],
            ))?,
            event_line(&kaya_event(
                "rel-1",
                "model.relationship.asserted",
                ("Relationship", "kaya/Experiment/e-1"),
                ("human", "alice"),
                json!({ "relationship": "investigates", "from": "kaya/Experiment/e-1", "to": "kaya/Question/q-1" }),
                ("kaya", "0.1.0", "rel-1"),
                &[],
            ))?,
        ],
    )?;

    assert_success(&run(&dir, &["build", "--allow-uncommitted"])?)?;
    let first = snapshot_docs_research(&dir)?;

    let built = assert_success(&run(
        &dir,
        &["build", "--allow-uncommitted", "--instrument"],
    )?)?;
    assert_eq!(
        built["envelope_kind"],
        json!("build"),
        "an instrumented build emits the normal build envelope: {built}"
    );
    assert_eq!(
        built["data"]["render_invocations"],
        json!(0),
        "a second identical build renders nothing: {built}"
    );
    assert_eq!(
        built["data"]["recomputed"],
        json!([]),
        "a second identical build rewrites nothing: {built}"
    );

    let second = snapshot_docs_research(&dir)?;
    assert_eq!(
        first, second,
        "the output tree is byte-identical after an incremental build"
    );

    // The state an all-skipped build persists must gate the next build too:
    // a third identical build still renders nothing, so the skip never
    // alternates back into a full render.
    let third = assert_success(&run(
        &dir,
        &["build", "--allow-uncommitted", "--instrument"],
    )?)?;
    assert_eq!(
        third["data"]["render_invocations"],
        json!(0),
        "the build after an all-skipped build still renders nothing: {third}"
    );

    Ok(())
}

#[test]
fn new_event_recomputes_affected_projections() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    init(&dir)?;
    let lines = vec![
        event_line(&kaya_event(
            "entity-1",
            "model.entity.created",
            ("Question", "kaya/Question/q-1"),
            ("human", "alice"),
            json!({ "attributes": { "title": "Q One" } }),
            ("kaya", "0.1.0", "entity-1"),
            &[],
        ))?,
        event_line(&kaya_event(
            "entity-2",
            "model.entity.created",
            ("Experiment", "kaya/Experiment/e-1"),
            ("human", "alice"),
            json!({ "attributes": { "title": "Exp One" } }),
            ("kaya", "0.1.0", "entity-2"),
            &[],
        ))?,
        event_line(&kaya_event(
            "rel-1",
            "model.relationship.asserted",
            ("Relationship", "kaya/Experiment/e-1"),
            ("human", "alice"),
            json!({ "relationship": "investigates", "from": "kaya/Experiment/e-1", "to": "kaya/Question/q-1" }),
            ("kaya", "0.1.0", "rel-1"),
            &[],
        ))?,
    ];
    write_ledger(&dir, &lines)?;

    assert_success(&run(&dir, &["build", "--allow-uncommitted"])?)?;
    let unchanged = assert_success(&run(
        &dir,
        &["build", "--allow-uncommitted", "--instrument"],
    )?)?;
    assert_eq!(
        unchanged["data"]["render_invocations"],
        json!(0),
        "a second identical build renders nothing: {unchanged}"
    );

    let mut updated = lines;
    updated.push(event_line(&kaya_event(
        "entity-3",
        "model.entity.created",
        ("Experiment", "kaya/Experiment/e-2"),
        ("human", "alice"),
        json!({ "attributes": { "title": "Exp Two" } }),
        ("kaya", "0.1.0", "entity-3"),
        &[],
    ))?);
    write_ledger(&dir, &updated)?;
    let recomputed = assert_success(&run(
        &dir,
        &["build", "--allow-uncommitted", "--instrument"],
    )?)?;
    let invocations = recomputed["data"]["render_invocations"]
        .as_i64()
        .ok_or("render_invocations is an integer")?;
    assert!(
        invocations > 0,
        "a new ledger event triggers at least one render: {recomputed}"
    );

    // Steady state: the build after the recompute renders nothing again.
    let steady = assert_success(&run(
        &dir,
        &["build", "--allow-uncommitted", "--instrument"],
    )?)?;
    assert_eq!(
        steady["data"]["render_invocations"],
        json!(0),
        "the build after a recompute settles back to zero renders: {steady}"
    );

    Ok(())
}

fn snapshot_docs_research(
    dir: &TempDir,
) -> Result<Vec<(String, String)>, Box<dyn std::error::Error>> {
    fn walk(
        root: &Path,
        dir: &Path,
        out: &mut Vec<(String, String)>,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let mut entries: Vec<_> = Vec::new();
        for entry in fs::read_dir(dir)? {
            entries.push(entry?.path());
        }
        entries.sort();
        for path in entries {
            if path.is_dir() {
                walk(root, &path, out)?;
            } else {
                let bytes = fs::read(&path)?;
                let mut hasher = Sha256::new();
                hasher.update(&bytes);
                let digest = format!("{:x}", hasher.finalize());
                let relative = path.strip_prefix(root)?.to_string_lossy().into_owned();
                out.push((relative, digest));
            }
        }
        Ok(())
    }

    let root = dir.path().join("docs/research");
    let mut snapshot = Vec::new();
    walk(&root, &root, &mut snapshot)?;
    Ok(snapshot)
}
