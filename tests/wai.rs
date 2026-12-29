//! Contract tests for the wai adapter: one event per markdown artifact,
//! deterministic replay, read-only capture, and atomic failure.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use kaya::adapters::{REGISTRY, wai};
use kaya::event::{ActorType, Event, to_line};
use kaya::model;

const PROJECT: &str = "kaya";

/// Fixed modification time for the artifact that has no date in its name.
const FIXED_MTIME_SECS: u64 = 1_760_000_000;

const ALPHA: &str = ".wai/projects/kaya/designs/2026-01-02-alpha.md";
const BETA: &str = ".wai/projects/kaya/designs/2026-01-03-beta design.md";
const RENAMED: &str = ".wai/projects/kaya/designs/renamed-design.md";
const RESEARCH: &str = ".wai/projects/kaya/research/2026-02-05-origin.md";
const HANDOFF: &str = ".wai/projects/kaya/handoffs/2026-03-06-latest.md";

type TestResult<T> = Result<T, Box<dyn std::error::Error>>;

fn write_file(root: &Path, relative: &str, contents: &str) -> TestResult<()> {
    let path = root.join(relative);
    fs::create_dir_all(path.parent().ok_or("fixture file has a parent")?)?;
    fs::write(path, contents)?;
    Ok(())
}

/// Three designs, one research, one handoff; the renamed design has no date.
fn fixture(root: &Path) -> TestResult<()> {
    for (relative, body) in [
        (ALPHA, "# alpha\n"),
        (BETA, "# beta\n"),
        (RENAMED, "# renamed\n"),
        (RESEARCH, "# origin\n"),
        (HANDOFF, "# latest\n"),
    ] {
        write_file(root, relative, body)?;
    }

    // Neither a non-markdown file nor an unknown kind directory is an artifact.
    write_file(root, ".wai/projects/kaya/designs/notes.txt", "not markdown")?;
    write_file(root, ".wai/projects/kaya/scratch/draft.md", "# draft\n")?;

    let renamed = root.join(RENAMED);
    let file = fs::File::options().write(true).open(&renamed)?;
    file.set_modified(SystemTime::UNIX_EPOCH + Duration::from_secs(FIXED_MTIME_SECS))?;
    Ok(())
}

fn fixed_mtime() -> String {
    chrono::DateTime::<chrono::Utc>::from(
        SystemTime::UNIX_EPOCH + Duration::from_secs(FIXED_MTIME_SECS),
    )
    .to_rfc3339_opts(chrono::SecondsFormat::Secs, true)
}

fn by_path<'a>(events: &'a [Event], relative: &str) -> TestResult<&'a Event> {
    Ok(events
        .iter()
        .find(|event| event.data["path"] == relative)
        .ok_or(format!("no event for {relative}"))?)
}

/// Every file under `root`, relative path -> bytes, sorted.
fn snapshot(root: &Path) -> TestResult<Vec<(String, Vec<u8>)>> {
    let mut files = Vec::new();
    let mut stack: Vec<PathBuf> = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        collect_dir(root, &dir, &mut stack, &mut files)?;
    }
    files.sort();
    Ok(files)
}

fn collect_dir(
    root: &Path,
    dir: &Path,
    stack: &mut Vec<PathBuf>,
    files: &mut Vec<(String, Vec<u8>)>,
) -> TestResult<()> {
    for entry in fs::read_dir(dir)? {
        let path = entry?.path();
        if path.is_dir() {
            stack.push(path);
            continue;
        }
        let relative = path
            .strip_prefix(root)
            .map_err(|e| e.to_string())?
            .to_string_lossy()
            .replace('\\', "/");
        files.push((relative, fs::read(&path)?));
    }
    Ok(())
}

#[test]
fn capture_emits_one_event_per_markdown_artifact() -> TestResult<()> {
    let temp = tempfile::tempdir()?;
    fixture(temp.path())?;

    let events = wai::capture(temp.path(), PROJECT).map_err(|e| e.to_string())?;
    assert_eq!(events.len(), 5);

    for event in &events {
        assert_eq!(event.schema, "kaya.event/v0");
        assert_eq!(event.r#type, "capture.artifact.observed");
        assert_eq!(event.actor.r#type, ActorType::Tool);
        assert_eq!(event.actor.name, "wai");
        assert_eq!(event.subject.r#type, "Artifact");

        let data = event.data.as_object().ok_or("data is an object")?;
        // kind + path always; title + title_digest join when the artifact
        // carries a `# ` heading (all fixtures do).
        assert_eq!(data.len(), 4);
        assert!(data.contains_key("kind"));
        assert!(data.contains_key("path"));
        for forbidden in [
            "verdict",
            "conclusion",
            "interpretation",
            "hypothesis_verdict",
            "hypothesis_status",
        ] {
            assert!(
                !data.contains_key(forbidden),
                "{forbidden} is interpretation"
            );
        }
    }

    let alpha = by_path(&events, ALPHA)?;
    assert_eq!(alpha.subject.id, "kaya/Artifact/designs-2026-01-02-alpha");
    assert_eq!(alpha.data["kind"], "designs");
    assert_eq!(alpha.timestamp, "2026-01-02T00:00:00Z");
    assert_eq!(alpha.provenance.tool, "wai");
    assert_eq!(alpha.provenance.version, "2026.10.10");
    assert_eq!(alpha.provenance.reference, ALPHA);
    assert_eq!(alpha.artifacts, vec![ALPHA.to_string()]);

    let beta = by_path(&events, BETA)?;
    assert_eq!(
        beta.subject.id,
        "kaya/Artifact/designs-2026-01-03-beta-design"
    );
    assert_eq!(beta.data["kind"], "designs");

    let renamed = by_path(&events, RENAMED)?;
    assert_eq!(renamed.subject.id, "kaya/Artifact/designs-renamed-design");
    assert_eq!(renamed.timestamp, fixed_mtime());

    let research = by_path(&events, RESEARCH)?;
    assert_eq!(
        research.subject.id,
        "kaya/Artifact/research-2026-02-05-origin"
    );
    assert_eq!(research.data["kind"], "research");

    let handoff = by_path(&events, HANDOFF)?;
    assert_eq!(
        handoff.subject.id,
        "kaya/Artifact/handoffs-2026-03-06-latest"
    );
    assert_eq!(handoff.data["kind"], "handoffs");
    Ok(())
}

#[test]
fn capture_sorts_by_id_and_replays_byte_identically() -> TestResult<()> {
    let temp = tempfile::tempdir()?;
    fixture(temp.path())?;

    let first = wai::capture(temp.path(), PROJECT).map_err(|e| e.to_string())?;
    let second = wai::capture(temp.path(), PROJECT).map_err(|e| e.to_string())?;

    assert!(
        first.windows(2).all(|pair| pair[0].id < pair[1].id),
        "events are sorted by id"
    );
    for event in &first {
        assert!(event.id.starts_with("evt-"));
        assert_eq!(event.id.len(), 4 + 26);
        assert!(
            event.id[4..]
                .bytes()
                .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte)),
            "id suffix is lowercase hex"
        );
    }

    assert_eq!(first, second);
    let first_lines: Vec<String> = first
        .iter()
        .map(to_line)
        .collect::<Result<Vec<String>, _>>()?;
    let second_lines: Vec<String> = second
        .iter()
        .map(to_line)
        .collect::<Result<Vec<String>, _>>()?;
    assert_eq!(first_lines, second_lines);
    Ok(())
}

#[test]
fn same_stem_under_two_kinds_yields_distinct_nodes() -> TestResult<()> {
    let temp = tempfile::tempdir()?;
    let designs = ".wai/projects/kaya/designs/shared.md";
    let research = ".wai/projects/kaya/research/shared.md";
    write_file(temp.path(), designs, "# design\n")?;
    write_file(temp.path(), research, "# research\n")?;

    let events = wai::capture(temp.path(), PROJECT).map_err(|e| e.to_string())?;
    assert_eq!(events.len(), 2);

    let subjects: Vec<&str> = events
        .iter()
        .map(|event| event.subject.id.as_str())
        .collect();
    assert!(subjects.contains(&"kaya/Artifact/designs-shared"));
    assert!(subjects.contains(&"kaya/Artifact/research-shared"));
    assert_ne!(events[0].id, events[1].id, "the records keep distinct ids");

    let graph = model::build(&events).map_err(|e| e.to_string())?;
    assert_eq!(graph.nodes().count(), 2);
    assert!(graph.node("kaya/Artifact/designs-shared").is_some());
    assert!(graph.node("kaya/Artifact/research-shared").is_some());
    Ok(())
}

#[test]
fn subject_ids_separate_wai_source_projects() -> TestResult<()> {
    let temp = tempfile::tempdir()?;
    write_file(
        temp.path(),
        ".wai/projects/kaya/designs/shared.md",
        "# kaya\n",
    )?;
    write_file(
        temp.path(),
        ".wai/projects/other/designs/shared.md",
        "# other\n",
    )?;

    let events = wai::capture(temp.path(), PROJECT).map_err(|e| e.to_string())?;
    let subjects: Vec<&str> = events
        .iter()
        .map(|event| event.subject.id.as_str())
        .collect();
    assert!(subjects.contains(&"kaya/Artifact/designs-shared"));
    assert!(subjects.contains(&"other/Artifact/designs-shared"));

    let graph = model::build(&events).map_err(|e| e.to_string())?;
    assert_eq!(graph.nodes().count(), 2);
    Ok(())
}

#[test]
fn event_id_digests_the_project_namespace() -> TestResult<()> {
    let temp = tempfile::tempdir()?;
    fixture(temp.path())?;

    let first = wai::capture(temp.path(), PROJECT).map_err(|e| e.to_string())?;
    let second = wai::capture(temp.path(), "other-project").map_err(|e| e.to_string())?;

    assert_eq!(first.len(), second.len());
    for event in &first {
        let reference = event.provenance.reference.as_str();
        let counterpart = second
            .iter()
            .find(|candidate| candidate.provenance.reference == reference)
            .ok_or("both captures cover the same records")?;
        assert_eq!(
            event.data, counterpart.data,
            "the same source produces the same payload"
        );
        assert_ne!(
            event.id, counterpart.id,
            "the project namespace is part of the event identity"
        );
    }
    Ok(())
}

#[test]
fn capture_writes_nothing_to_the_source_tree() -> TestResult<()> {
    let temp = tempfile::tempdir()?;
    fixture(temp.path())?;

    let before = snapshot(temp.path())?;
    wai::capture(temp.path(), PROJECT).map_err(|e| e.to_string())?;
    let after = snapshot(temp.path())?;

    assert_eq!(before, after);
    Ok(())
}

#[test]
fn missing_wai_tree_yields_no_events() -> TestResult<()> {
    let temp = tempfile::tempdir()?;
    assert!(
        wai::capture(temp.path(), PROJECT)
            .map_err(|e| e.to_string())?
            .is_empty()
    );

    fs::create_dir_all(temp.path().join(".wai"))?;
    assert!(
        wai::capture(temp.path(), PROJECT)
            .map_err(|e| e.to_string())?
            .is_empty()
    );
    Ok(())
}

#[cfg(unix)]
#[test]
fn unreadable_record_aborts_atomically() -> TestResult<()> {
    use std::os::unix::fs::PermissionsExt;

    let temp = tempfile::tempdir()?;
    fixture(temp.path())?;

    let victim = temp.path().join(BETA);
    fs::set_permissions(&victim, fs::Permissions::from_mode(0o000))?;

    // A privileged runner can still read mode 000; the property needs an
    // actually unreadable record.
    if fs::read(&victim).is_ok() {
        fs::set_permissions(&victim, fs::Permissions::from_mode(0o644))?;
        return Ok(());
    }

    let error = wai::capture(temp.path(), PROJECT)
        .err()
        .ok_or("an unreadable record aborts capture")?;

    fs::set_permissions(&victim, fs::Permissions::from_mode(0o644))?;

    assert_eq!(error.label, "kaya.adapters.failure_atomic");
    assert!(error.message.contains("wai"), "names the source: {error}");
    assert!(error.message.contains(BETA), "names the record: {error}");
    assert!(
        error
            .to_string()
            .starts_with("kaya.adapters.failure_atomic: ")
    );
    Ok(())
}

#[test]
fn unparsable_record_aborts_atomically() -> TestResult<()> {
    let temp = tempfile::tempdir()?;
    fixture(temp.path())?;

    let record = ".wai/projects/kaya/research/undated-binary.md";
    fs::write(temp.path().join(record), [0xff_u8, 0xfe])?;

    let error = wai::capture(temp.path(), PROJECT)
        .err()
        .ok_or("an unparsable record aborts capture")?;
    assert_eq!(error.label, "kaya.adapters.failure_atomic");
    assert!(error.message.contains("wai"), "names the source: {error}");
    assert!(error.message.contains(record), "names the record: {error}");
    Ok(())
}

#[test]
fn registry_names_the_wai_source_contract() -> TestResult<()> {
    let registration = REGISTRY
        .iter()
        .find(|entry| entry.name == "wai")
        .ok_or("wai is registered")?;

    assert!(registration.source_contract.contains(".wai"));
    assert!(registration.source_contract.contains("artifact tree"));
    Ok(())
}

// kaya-q5e: content-derived capture attributes (bounded first-heading title
// and digest). RED-first pins for the planned derivation in plan.md.
