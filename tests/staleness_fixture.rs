//! The committed-record fixture behind the staleness and doctor suites: a
//! disposable git repository with `kaya init`, the committed model seed, a
//! compiled and published projection tree, and the helper vocabulary
//! (citations, corrections, snapshots) both suites share.

#![allow(dead_code)] // shared across suites; each uses a subset

use std::collections::BTreeMap;
use std::fs;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use assert_cmd::Command as AssertCommand;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use tempfile::TempDir;

#[path = "common/mod.rs"]
mod common;

pub(crate) use common::parse_envelope;

pub(crate) const LEDGER: &str = ".kaya/ledger.jsonl";
pub(crate) const SEED: &str = ".kaya/seeds/add-core-research-record.jsonl";
pub(crate) const INDEX: &str = "docs/research/index.md";
pub(crate) const INDEX_BEGIN: &str = "<!-- kaya:begin generated:orientation.research-map -->";

/// The human-owned region of the research index.
pub(crate) const AUTHORED_BEGIN: &str = "<!-- kaya:authored -->";
pub(crate) const AUTHORED_END: &str = "<!-- kaya:end authored -->";

/// Authored prose the fixture seeds before `build` ever runs.
pub(crate) const AUTHORED_PROSE: &str = "Human interpretation of the compiled record.";

/// A foreign tool's managed block: bytes kaya never interprets or writes.
pub(crate) const FOREIGN_BLOCK: &str = "\
<!-- other-tool:begin -->
foreign
<!-- other-tool:end -->
";

/// The ordinal the fixture's single authored block receives.
pub(crate) const BLOCK: &str = "authored-1";

/// An id no ledger contains.
pub(crate) const UNKNOWN_EVENT: &str = "evt-000000000000000000000000";

/// A fresh, non-superseding observation appended to the fixture ledger.
pub(crate) const NEW_EVIDENCE: &str = "evt-feedfacefeedfacefeedface";

/// The correction event appended to the fixture ledger.
pub(crate) const CORRECTION: &str = "evt-feedfacefeedfacefeedfac1";

/// A second correction appended after the first is acknowledged.
pub(crate) const SECOND_CORRECTION: &str = "evt-feedfacefeedfacefeedfac2";

pub(crate) struct Fixture {
    pub(crate) dir: TempDir,
}

impl Fixture {
    /// A committed record: the model seed is committed before `build`, and the
    /// compiled research and publication trees are committed afterwards.
    pub(crate) fn new() -> Self {
        let dir = tempfile::tempdir().unwrap_or_else(|error| panic!("temp workspace: {error}"));
        let root = dir.path();

        init_repository(root);
        create_record(root);

        git(root, &["add", "--all"]);
        git(
            root,
            &["commit", "--quiet", "--message", "record the model seed"],
        );

        compile_projection(root);
        git(root, &["add", "--all"]);
        git(
            root,
            &[
                "commit",
                "--quiet",
                "--message",
                "commit the compiled record",
            ],
        );
        Self { dir }
    }

    pub(crate) fn root(&self) -> &Path {
        self.dir.path()
    }

    pub(crate) fn output(&self, args: &[&str]) -> Output {
        let mut command = AssertCommand::cargo_bin("kaya")
            .unwrap_or_else(|error| panic!("kaya binary is built: {error}"));
        command.current_dir(self.root()).args(args);
        command
            .output()
            .unwrap_or_else(|error| panic!("kaya runs: {error}"))
    }
}

/// A git repository with a fixed identity and no user configuration.
pub(crate) fn init_repository(root: &Path) {
    git(root, &["init", "--quiet"]);
    git(root, &["config", "user.name", "kaya staleness"]);
    git(root, &["config", "user.email", "staleness@example.invalid"]);
}

/// Create the ledger and import the committed model seed.
pub(crate) fn create_record(root: &Path) {
    run_ok(root, &["init"]);
    let seed = manifest_dir().join(SEED);
    let seed = seed
        .to_str()
        .unwrap_or_else(|| panic!("the seed path is UTF-8"));
    run_ok(root, &["import", "model", "--file", seed]);
}

/// Seed the authored index, then compile and publish the projections.
pub(crate) fn compile_projection(root: &Path) {
    seed_authored_index(root);
    run_ok(root, &["build"]);
    run_ok(root, &["publish"]);

    let index = fs::read_to_string(root.join(INDEX))
        .unwrap_or_else(|error| panic!("build writes the research index: {error}"));
    assert!(
        index.contains(INDEX_BEGIN),
        "the fixture index carries the managed research map block: {index}"
    );
    assert!(
        index.contains(FOREIGN_BLOCK) && index.contains(AUTHORED_PROSE),
        "the projection preserves the seeded authored and foreign bytes: {index}"
    );
}

pub(crate) fn manifest_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// Seed the research index with authored prose and a foreign managed block.
pub(crate) fn seed_authored_index(root: &Path) {
    let path = root.join(INDEX);
    fs::create_dir_all(
        path.parent()
            .unwrap_or_else(|| panic!("the index has a parent")),
    )
    .unwrap_or_else(|error| panic!("create the research directory: {error}"));
    let mut document = String::from("# Research index\n\n");
    document.push_str(FOREIGN_BLOCK);
    document.push('\n');
    document.push_str(AUTHORED_BEGIN);
    document.push('\n');
    document.push_str(AUTHORED_PROSE);
    document.push('\n');
    document.push_str(AUTHORED_END);
    document.push('\n');
    fs::write(&path, document)
        .unwrap_or_else(|error| panic!("seed the authored research index: {error}"));
}

/// Run the built binary, requiring exit 0 and an ok envelope.
pub(crate) fn run_ok(workspace: &Path, args: &[&str]) -> Value {
    let mut command = AssertCommand::cargo_bin("kaya")
        .unwrap_or_else(|error| panic!("kaya binary is built: {error}"));
    command.current_dir(workspace).args(args);
    let output = command
        .output()
        .unwrap_or_else(|error| panic!("kaya runs: {error}"));
    assert!(
        output.status.success(),
        "kaya {args:?} exited with {:?}: {}",
        output.status.code(),
        stderr(&output)
    );
    let envelope = parse_envelope(&output);
    assert_eq!(
        envelope["ok"],
        json!(true),
        "kaya {args:?} returned an error envelope: {envelope}"
    );
    envelope
}

/// A git command with a deterministic identity and no user configuration.
pub(crate) fn git_command(workspace: &Path) -> Command {
    let mut command = Command::new("git");
    command
        .arg("-C")
        .arg(workspace)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_SYSTEM", "/dev/null")
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .env_remove("GIT_INDEX_FILE")
        .env("GIT_AUTHOR_NAME", "kaya staleness")
        .env("GIT_AUTHOR_EMAIL", "staleness@example.invalid")
        .env("GIT_COMMITTER_NAME", "kaya staleness")
        .env("GIT_COMMITTER_EMAIL", "staleness@example.invalid")
        .env("GIT_AUTHOR_DATE", "2026-11-18T00:00:00+00:00")
        .env("GIT_COMMITTER_DATE", "2026-11-18T00:00:00+00:00");
    command
}

/// Run one git command, requiring success.
pub(crate) fn git(workspace: &Path, args: &[&str]) {
    let output = git_command(workspace)
        .args(args)
        .output()
        .unwrap_or_else(|error| panic!("git runs: {error}"));
    assert!(
        output.status.success(),
        "git {args:?} failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

pub(crate) fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

pub(crate) fn exit_code(output: &Output) -> i32 {
    output
        .status
        .code()
        .unwrap_or_else(|| panic!("kaya exited without a code: {}", stderr(output)))
}

/// The `data.stale` entries a build or check reports.
pub(crate) fn stale_entries(envelope: &Value) -> Vec<Value> {
    envelope["data"]["stale"]
        .as_array()
        .unwrap_or_else(|| panic!("the envelope reports data.stale as an array: {envelope}"))
        .clone()
}

/// The `data.drift` entries a check reports.
pub(crate) fn drift_entries(envelope: &Value) -> Vec<Value> {
    envelope["data"]["drift"]
        .as_array()
        .unwrap_or_else(|| panic!("check reports data.drift as an array: {envelope}"))
        .clone()
}

/// Assert a failure envelope and return its `(label, message)`.
pub(crate) fn assert_error(envelope: &Value, label_prefix: &str) -> (String, String) {
    assert_eq!(
        envelope["ok"],
        json!(false),
        "a refusal is an error envelope: {envelope}"
    );
    let error = envelope
        .get("error")
        .filter(|error| !error.is_null())
        .unwrap_or_else(|| panic!("a refusal carries an error: {envelope}"));
    let label = error["label"]
        .as_str()
        .unwrap_or_else(|| panic!("a refusal names its label: {envelope}"))
        .to_owned();
    assert!(
        label.starts_with(label_prefix),
        "the refusal label {label:?} belongs to the {label_prefix} namespace: {envelope}"
    );
    let message = error["message"]
        .as_str()
        .unwrap_or_else(|| panic!("a refusal names its cause: {envelope}"))
        .to_owned();
    (label, message)
}

pub(crate) fn read_document(root: &Path) -> String {
    fs::read_to_string(root.join(INDEX))
        .unwrap_or_else(|error| panic!("the research index is readable: {error}"))
}

/// Cite `ids` from the fixture's authored block with one marker line.
pub(crate) fn cite(root: &Path, ids: &[String]) {
    assert!(!ids.is_empty(), "a citation marker names at least one id");
    let marker = format!("<!-- kaya:cites {} -->", ids.join(" "));
    let document = read_document(root);
    assert!(
        !document.contains(&marker),
        "the authored block does not carry {marker} yet: {document}"
    );
    let cited = format!("{AUTHORED_PROSE}\n{marker}");
    let updated = document.replacen(AUTHORED_PROSE, &cited, 1);
    assert_ne!(updated, document, "the authored prose carries the marker");
    fs::write(root.join(INDEX), updated)
        .unwrap_or_else(|error| panic!("cite the evidence from authored prose: {error}"));
}

/// Put `marker` in the document header, outside every authored block.
pub(crate) fn insert_uncategorized_marker(root: &Path, marker: &str) {
    let document = read_document(root);
    let header = "# Research index\n";
    let updated = document.replacen(header, &format!("{header}\n{marker}\n"), 1);
    assert_ne!(updated, document, "the document header carries the marker");

    let authored = updated
        .find(AUTHORED_BEGIN)
        .unwrap_or_else(|| panic!("the index carries an authored block: {updated}"));
    let placed = updated
        .find(marker)
        .unwrap_or_else(|| panic!("the marker survives insertion: {updated}"));
    assert!(
        placed < authored,
        "the marker sits outside the authored block: {updated}"
    );
    fs::write(root.join(INDEX), updated)
        .unwrap_or_else(|error| panic!("write the uncategorized marker: {error}"));
}

/// The authored bytes of the research index, markers included.
pub(crate) fn authored_bytes(root: &Path) -> Vec<u8> {
    let document = read_document(root);
    let start = document
        .find(AUTHORED_BEGIN)
        .unwrap_or_else(|| panic!("the index carries an authored block: {document}"));
    let rest = &document[start..];
    let end = rest
        .find(AUTHORED_END)
        .unwrap_or_else(|| panic!("the authored block is closed: {document}"))
        + AUTHORED_END.len();
    rest.as_bytes()[..end].to_vec()
}

/// Every event the worktree ledger records, in file order.
pub(crate) fn ledger_events(root: &Path) -> Vec<Value> {
    let text = fs::read_to_string(root.join(LEDGER))
        .unwrap_or_else(|error| panic!("the ledger is readable: {error}"));
    text.lines()
        .map(|line| {
            serde_json::from_str(line)
                .unwrap_or_else(|error| panic!("a ledger line is one JSON event ({error}): {line}"))
        })
        .collect()
}

/// The last event the worktree ledger records.
pub(crate) fn last_ledger_event(root: &Path) -> Value {
    ledger_events(root)
        .pop()
        .unwrap_or_else(|| panic!("the ledger records at least one event"))
}

/// The exact bytes of the worktree ledger.
pub(crate) fn ledger_bytes(root: &Path) -> Vec<u8> {
    fs::read(root.join(LEDGER)).unwrap_or_else(|error| panic!("the ledger is readable: {error}"))
}

/// Append one event as a newline-terminated ledger line.
pub(crate) fn append_event(root: &Path, event: &Value) {
    let mut line = serde_json::to_string(event)
        .unwrap_or_else(|error| panic!("the event serializes to one JSON line: {error}"));
    line.push('\n');
    let mut ledger = fs::OpenOptions::new()
        .append(true)
        .open(root.join(LEDGER))
        .unwrap_or_else(|error| panic!("the ledger is appended to, never rewritten: {error}"));
    ledger
        .write_all(line.as_bytes())
        .unwrap_or_else(|error| panic!("append the event line: {error}"));
}

/// A valid observation that supersedes nothing: a newly created Finding.
pub(crate) fn new_evidence_event() -> Value {
    json!({
        "id": NEW_EVIDENCE,
        "schema": "kaya.event/v0",
        "type": "model.entity.created",
        "timestamp": "2026-11-20T00:00:00Z",
        "actor": { "type": "human", "name": "charly" },
        "subject": { "type": "Finding", "id": "kaya/Finding/F-staleness-900" },
        "data": { "attributes": { "title": "newly captured evidence" } },
        "provenance": {
            "tool": "kaya",
            "version": "0.1.0",
            "reference": "kaya/Finding/F-staleness-900",
        },
        "artifacts": [],
    })
}

/// Append one correction that changes the effective data of every id in
/// `targets`, cloning the first target's envelope and taking a later
/// timestamp and a fresh id.
pub(crate) fn append_correction(root: &Path, targets: &[String]) {
    append_correction_event(root, CORRECTION, targets);
}

/// Append a further correction with its own id, after `append_correction` has
/// already claimed `CORRECTION`.
pub(crate) fn append_second_correction(root: &Path, targets: &[String]) {
    append_correction_event(root, SECOND_CORRECTION, targets);
}

pub(crate) fn append_correction_event(root: &Path, id: &str, targets: &[String]) {
    assert!(!targets.is_empty(), "a correction supersedes something");
    let events = ledger_events(root);
    assert!(
        !events.iter().any(|event| event["id"] == json!(id)),
        "the correction id is fresh: {id}"
    );
    let target = events
        .iter()
        .find(|event| targets.iter().any(|target| event["id"] == json!(target)))
        .unwrap_or_else(|| panic!("the cited id is in the ledger: {targets:?}"))
        .clone();

    let mut correction = target;
    correction["id"] = json!(id);
    correction["timestamp"] = json!("2026-11-20T00:00:00Z");
    correction["data"] = json!({
        "supersedes": targets,
        "attributes": { "title": "corrected by the staleness fixture" },
    });
    append_event(root, &correction);
}

/// One deterministic commit.
pub(crate) fn commit(root: &Path, message: &str) {
    git(root, &["add", "--all"]);
    git(root, &["commit", "--quiet", "--message", message]);
}

/// Every file digest under the research and publication projection trees.
pub(crate) fn snapshot_documents(root: &Path) -> BTreeMap<PathBuf, String> {
    let mut snapshot = BTreeMap::new();
    for tree in ["docs/research", "docs/public"] {
        collect_documents(root, &root.join(tree), &mut snapshot);
    }
    snapshot
}

pub(crate) fn collect_documents(root: &Path, dir: &Path, snapshot: &mut BTreeMap<PathBuf, String>) {
    let entries = fs::read_dir(dir).unwrap_or_else(|err| panic!("read {}: {err}", dir.display()));
    for entry in entries {
        let entry = entry.unwrap_or_else(|err| panic!("read an entry of {}: {err}", dir.display()));
        let path = entry.path();
        let file_type = entry
            .file_type()
            .unwrap_or_else(|error| panic!("tree entry type: {error}"));
        if file_type.is_dir() {
            collect_documents(root, &path, snapshot);
        } else if file_type.is_file() {
            let bytes =
                fs::read(&path).unwrap_or_else(|err| panic!("read {}: {err}", path.display()));
            let relative = path
                .strip_prefix(root)
                .unwrap_or_else(|error| panic!("path below the fixture root: {error}"))
                .to_path_buf();
            snapshot.insert(relative, format!("{:x}", Sha256::digest(&bytes)));
        }
    }
}

/// Cite the first seed event from the authored block, rebuild, publish, and
/// commit the cited state.
pub(crate) fn record_citing_first_event(fixture: &Fixture) -> String {
    let root = fixture.root();
    let cited = ledger_events(root)[0]["id"]
        .as_str()
        .unwrap_or_else(|| panic!("the first seed event carries an id"))
        .to_owned();
    cite(root, std::slice::from_ref(&cited));
    run_ok(root, &["build"]);
    run_ok(root, &["publish"]);
    commit(root, "cite the first seed event from authored prose");
    cited
}
