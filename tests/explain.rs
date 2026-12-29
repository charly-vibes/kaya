//! Integration tests for `kaya explain`: the read-only agent-experience
//! command that names every publication omission and the path that un-omits
//! it. Nothing here writes to the tree beyond `kaya init` on a fresh ledger.

use serde_json::{Value, json};
use tempfile::TempDir;

mod common;

use common::kaya;

type TestResult<T> = Result<T, Box<dyn std::error::Error>>;

fn init(dir: &TempDir) -> TestResult<()> {
    let output = kaya(dir).arg("init").output()?;
    assert!(
        output.status.success(),
        "init failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    Ok(())
}

fn envelope(output: &std::process::Output) -> TestResult<Value> {
    Ok(serde_json::from_slice(&output.stdout).map_err(|err| {
        format!(
            "expected one JSON envelope on stdout ({err}); stderr: {}",
            String::from_utf8_lossy(&output.stderr)
        )
    })?)
}

#[test]
fn explain_names_kind_feeder_seed_path_and_dependents() -> TestResult<()> {
    let dir = tempfile::tempdir()?;
    init(&dir)?;

    let output = kaya(&dir)
        .arg("explain")
        .arg("technical-reference")
        .output()?;
    assert!(
        output.status.success(),
        "explain technical-reference failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let env = envelope(&output)?;
    assert_eq!(env["ok"], json!(true));
    assert_eq!(env["envelope_kind"], json!("explain"));

    let data = &env["data"];
    assert_eq!(
        data["kind"],
        json!("reuse-handoff.technical-reference"),
        "the bare kind name resolves to its canonical block name"
    );
    assert_eq!(
        data["feeder"]["entity"],
        json!("Source"),
        "the block renders from Source nodes"
    );
    assert_eq!(
        data["feeder"]["attribute"],
        json!("spec"),
        "the required attribute is named"
    );
    let seed = data["seed_example"]
        .as_str()
        .ok_or("the kind ships a seed example")?;
    assert!(
        data["seed_example"].is_string() && !seed.is_empty(),
        "an unadaptered kind ships a copy-pasteable import model seed line"
    );
    assert!(
        seed.contains("import model"),
        "the seed example names the ingestion command"
    );
    let backs: Vec<&str> = data["backs"]
        .as_array()
        .ok_or("backs is a list")?
        .iter()
        .map(|v| v.as_str().ok_or("back names are strings"))
        .collect::<Result<Vec<&str>, _>>()?;
    assert!(
        backs.contains(&"how-to") && backs.contains(&"reference"),
        "the admission-table products this kind backs: {backs:?}"
    );
    assert_eq!(
        data["collections"],
        json!(["api-catalogue"]),
        "the collection keyed on this block is named"
    );
    assert_eq!(
        data["status"],
        json!("unpopulated"),
        "a fresh ledger has no Source(spec) nodes, so the kind is unpopulated"
    );
    Ok(())
}

#[test]
fn explain_without_argument_lists_omissions_with_reasons() -> TestResult<()> {
    let dir = tempfile::tempdir()?;
    init(&dir)?;

    let output = kaya(&dir).arg("explain").output()?;
    assert!(
        output.status.success(),
        "bare explain failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let env = envelope(&output)?;
    assert_eq!(env["ok"], json!(true));
    assert_eq!(env["envelope_kind"], json!("explain"));

    let omitted = env["data"]["omitted"]
        .as_array()
        .ok_or("omitted is a list")?;
    let names: Vec<&str> = omitted
        .iter()
        .map(|entry| entry["name"].as_str().ok_or("omission names are strings"))
        .collect::<Result<Vec<&str>, _>>()?;
    assert!(
        names.contains(&"how-to") && !names.contains(&"reference"),
        "how-to stays omitted on the unpopulated technical-reference; reference emits on the \
         always-rendering research-map: {names:?}"
    );
    assert!(
        names.contains(&"api-catalogue"),
        "the collection keyed on an unpopulated block is omitted: {names:?}"
    );
    for entry in omitted {
        assert_eq!(
            entry["reason"],
            json!("no-backing-document"),
            "every omission carries the pinned reason"
        );
        assert!(
            entry["admits"].is_array()
                && !entry["admits"]
                    .as_array()
                    .is_some_and(|list| list.is_empty()),
            "every omission names the kinds that would back it"
        );
    }
    Ok(())
}

#[test]
fn explain_refuses_unknown_name_with_closed_vocabularies() -> TestResult<()> {
    let dir = tempfile::tempdir()?;
    init(&dir)?;

    let output = kaya(&dir).arg("explain").arg("nonsense").output()?;
    assert!(!output.status.success(), "an unknown name must be refused");
    let env = envelope(&output)?;
    assert_eq!(env["ok"], json!(false));
    let label = env["error"]["label"].as_str().ok_or("labeled error")?;
    assert!(
        !label.is_empty(),
        "the refusal carries a stable error label"
    );
    let message = env["error"]["message"].as_str().ok_or("error message")?;
    assert!(
        message.contains("overview") && message.contains("glossary"),
        "the refusal names the closed product and collection vocabularies: {message}"
    );
    assert!(
        message.contains("orientation.project-overview"),
        "the refusal names the closed document-kind vocabulary: {message}"
    );
    Ok(())
}

#[test]
fn explain_product_view_agrees_with_the_bare_census() -> TestResult<()> {
    let dir = tempfile::tempdir()?;
    init(&dir)?;

    // One Question populates the exploration brief, and brief.md is in both
    // read lists, so tutorial reads emitted from the named view and the
    // census alike.
    let output = kaya(&dir)
        .args(["question", "does explain match publish", "--actor", "probe"])
        .output()?;
    assert!(
        output.status.success(),
        "capture question failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    let output = kaya(&dir).args(["explain", "tutorial"]).output()?;
    let env = envelope(&output)?;
    assert_eq!(env["ok"], json!(true));
    assert_eq!(
        env["data"]["status"],
        json!("emitted"),
        "the populated brief backs tutorial: brief.md is in both read lists"
    );
    assert!(
        env["data"]["note"].is_null(),
        "no structural caveat remains once the reader set reads the brief"
    );

    let output = kaya(&dir).arg("explain").output()?;
    let env = envelope(&output)?;
    let names: Vec<&str> = env["data"]["omitted"]
        .as_array()
        .ok_or("omitted is a list")?
        .iter()
        .map(|entry| entry["name"].as_str().ok_or("omission names are strings"))
        .collect::<Result<Vec<&str>, _>>()?;
    assert!(
        !names.contains(&"tutorial"),
        "the census agrees with the named view: tutorial is emitted: {names:?}"
    );
    Ok(())
}

#[test]
fn wrong_typed_feeder_attribute_reads_refused() -> TestResult<()> {
    let dir = tempfile::tempdir()?;
    init(&dir)?;

    // A present-but-non-string feeder attribute refuses the build with
    // kaya.projection.reuse_attribute; explain must say "refused" naming
    // the node, never "unpopulated".
    let ledger = dir.path().join(".kaya/ledger.jsonl");
    std::fs::create_dir_all(ledger.parent().ok_or("ledger parent")?)?;
    std::fs::write(
        &ledger,
        format!(
            "{}\n",
            json!({
                "id": "event-spec-source",
                "schema": "kaya.event/v0",
                "type": "model.entity.created",
                "timestamp": "2026-11-25T09:00:00Z",
                "actor": { "type": "human", "name": "alice" },
                "subject": { "type": "Source", "id": "kaya/Source/spec-bad" },
                "data": { "attributes": { "spec": 42 } },
                "provenance": { "tool": "kaya", "version": "0.1.0", "reference": "event-spec-source" },
                "artifacts": [],
            })
        ),
    )?;

    let output = kaya(&dir)
        .args(["explain", "technical-reference"])
        .output()?;
    let env = envelope(&output)?;
    assert_eq!(env["ok"], json!(true));
    assert_eq!(
        env["data"]["status"],
        json!("refused"),
        "a wrong-typed feeder attribute refuses the kind, not unpopulated"
    );
    assert_eq!(
        env["data"]["refusals"],
        json!([{ "node": "kaya/Source/spec-bad", "attribute": "spec" }]),
        "the kind view names the offending node and attribute"
    );

    let output = kaya(&dir).arg("explain").output()?;
    let env = envelope(&output)?;
    let refused: Vec<&Value> = env["data"]["omitted"]
        .as_array()
        .ok_or("omitted is a list")?
        .iter()
        .filter(|entry| entry["reason"] == json!("refused-attribute"))
        .collect();
    let catalogue = refused
        .iter()
        .find(|entry| entry["name"] == json!("api-catalogue"))
        .ok_or("the collection backed by the technical reference reports refused")?;
    assert_eq!(
        catalogue["tier"],
        json!("collection"),
        "the api-catalogue census row: {catalogue}"
    );
    assert_eq!(catalogue["reason"], json!("refused-attribute"));
    assert_eq!(catalogue["nodes"], json!(["kaya/Source/spec-bad"]));
    assert_eq!(
        catalogue["admits"],
        json!(["reuse-handoff.technical-reference"])
    );
    assert!(
        refused
            .iter()
            .any(|entry| entry["name"] == json!("reference")
                && entry["tier"] == json!("product")
                && entry["nodes"] == json!(["kaya/Source/spec-bad"])),
        "every product admitting the refused kind reads refused: {refused:?}"
    );
    assert!(
        !refused
            .iter()
            .any(|entry| entry["name"] == json!("overview")),
        "products whose kinds are untouched keep the plain omission reason"
    );
    Ok(())
}

#[test]
fn commit_refusal_requires_non_blank_path_like_build() -> TestResult<()> {
    let dir = tempfile::tempdir()?;
    init(&dir)?;

    // The build reaches the commit check only through a non-blank string
    // path; a wrong-typed commit with no path builds fine, so explain must
    // keep reading unpopulated, never refused.
    let ledger = dir.path().join(".kaya/ledger.jsonl");
    std::fs::create_dir_all(ledger.parent().ok_or("ledger parent")?)?;
    std::fs::write(
        &ledger,
        format!(
            "{}\n",
            json!({
                "id": "event-commit-source",
                "schema": "kaya.event/v0",
                "type": "model.entity.created",
                "timestamp": "2026-11-25T09:10:00Z",
                "actor": { "type": "human", "name": "alice" },
                "subject": { "type": "Source", "id": "kaya/Source/commit-only" },
                "data": { "attributes": { "commit": 42 } },
                "provenance": { "tool": "kaya", "version": "0.1.0", "reference": "event-commit-source" },
                "artifacts": [],
            })
        ),
    )?;

    let output = kaya(&dir)
        .args(["explain", "reproduction-package"])
        .output()?;
    let env = envelope(&output)?;
    assert_eq!(
        env["data"]["status"],
        json!("unpopulated"),
        "commit without a path never reaches the build's commit check"
    );
    assert!(
        env["data"].get("refusals").is_none(),
        "no refusals are reported when the build would accept the graph"
    );
    Ok(())
}

#[test]
fn brief_backed_tutorial_publishes() -> TestResult<()> {
    let dir = tempfile::tempdir()?;
    init(&dir)?;

    let output = kaya(&dir)
        .args(["question", "read the brief", "--actor", "probe"])
        .output()?;
    assert!(
        output.status.success(),
        "capture question failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    let output = kaya(&dir).args(["build", "--allow-uncommitted"]).output()?;
    assert!(
        output.status.success(),
        "build failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let output = kaya(&dir).arg("publish").output()?;
    assert!(
        output.status.success(),
        "publish failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    let page = dir.path().join("docs/public/tutorial.md");
    assert!(
        page.exists(),
        "a populated exploration brief backs tutorial: publish writes the page"
    );
    Ok(())
}

#[test]
fn explain_covers_every_document_kind() -> TestResult<()> {
    let dir = tempfile::tempdir()?;
    init(&dir)?;

    // Vocabulary parity: the contract table must know every kind the
    // publication source map admits, or the census silently narrows.
    assert_eq!(
        kaya::publication::DOCUMENT_KINDS.len(),
        11,
        "the pinned kind vocabulary"
    );
    for kind in kaya::publication::DOCUMENT_KINDS {
        let output = kaya(&dir).arg("explain").arg(kind).output()?;
        let env = envelope(&output)?;
        assert_eq!(
            env["ok"],
            json!(true),
            "explain must know kind {kind} ({})",
            env["error"]
        );
        assert_eq!(
            env["data"]["kind"],
            json!(kind),
            "every document kind answers by its block name"
        );
    }
    Ok(())
}
