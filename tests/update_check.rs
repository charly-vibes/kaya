//! Integration tests for the release-aware update notice: a seeded cache
//! claiming a newer version must surface one stderr line, never touch the
//! stdout envelope, and stay suppressible from the environment.

use assert_cmd::Command;
use std::fs;
use std::process::Output;
use tempfile::TempDir;

mod common;

use common::parse_envelope;

const CRATE: &str = "kaya-vibes";
const NEWER: &str = "999.0.0";
const TTL: u64 = 7 * 24 * 60 * 60;

/// Env vars that make the mechanism skip (genesis's own CI awareness) or that
/// kaya's opt-out honors; the suite controls all of them explicitly so the
/// host environment cannot leak in.
const NOISE_VARS: &[&str] = &[
    "CI",
    "TF_BUILD",
    "GITHUB_ACTIONS",
    "GITLAB_CI",
    "GENESIS_NO_UPDATE_CHECK",
    "GENESIS_UPDATE_CHECK_DEBUG",
    "KAYA_UPDATE_CHECK",
    "XDG_CACHE_HOME",
];

/// Seed the genesis update-check cache with `latest` and return a command
/// builder whose cache root is a private tempdir.
fn seeded(latest: &str) -> Result<(TempDir, Command), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    let update_dir = dir.path().join("genesis").join("update-check");
    fs::create_dir_all(&update_dir)?;
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)?
        .as_secs();
    fs::write(
        update_dir.join(format!("{CRATE}.json")),
        serde_json::json!({
            "checked_at": now,
            "latest": latest,
            "published_at": null,
            "ttl_secs": TTL,
        })
        .to_string(),
    )?;
    let mut command = Command::cargo_bin("kaya")?;
    command.current_dir(dir.path());
    for var in NOISE_VARS {
        command.env_remove(var);
    }
    command.env("XDG_CACHE_HOME", dir.path());
    Ok((dir, command))
}

/// The plainest command whose stdout envelope is deterministic.
fn probe(command: &mut Command) -> Result<Output, Box<dyn std::error::Error>> {
    Ok(command.args(["init"]).output()?)
}

#[test]
fn update_notice_names_the_newer_release_on_stderr() -> Result<(), Box<dyn std::error::Error>> {
    let (_dir, mut command) = seeded(NEWER)?;
    let output = probe(&mut command)?;
    assert!(output.status.success(), "status still succeeds");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains(&format!("{CRATE} {NEWER} available")),
        "the notice names the crate and the newer version: {stderr:?}"
    );
    assert_eq!(
        stderr.lines().count(),
        1,
        "exactly one notice line: {stderr:?}"
    );

    Ok(())
}

#[test]
fn stdout_is_byte_identical_with_and_without_the_check() -> Result<(), Box<dyn std::error::Error>> {
    let (_checked, mut without_cache) = seeded(NEWER)?;
    // A CI environment is the mechanism's own disable switch: the check
    // never runs, so this run's stdout is the untouched baseline.
    without_cache.env("CI", "1");
    let baseline = probe(&mut without_cache)?;

    let (_dir, mut checked) = seeded(NEWER)?;
    let noticed = probe(&mut checked)?;

    assert_eq!(
        noticed.stdout, baseline.stdout,
        "the notice never touches the stdout envelope bytes"
    );
    assert_eq!(noticed.status.code(), baseline.status.code());

    Ok(())
}

#[test]
fn opt_out_via_kaya_update_check_zero() -> Result<(), Box<dyn std::error::Error>> {
    let (_dir, mut command) = seeded(NEWER)?;
    command.env("KAYA_UPDATE_CHECK", "0");
    let output = probe(&mut command)?;
    assert!(output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        !stderr.contains(NEWER),
        "the opt-out suppresses the notice: {stderr:?}"
    );

    Ok(())
}

#[test]
fn current_version_cache_stays_silent() -> Result<(), Box<dyn std::error::Error>> {
    let version = env!("CARGO_PKG_VERSION");
    let (_dir, mut command) = seeded(version)?;
    let output = probe(&mut command)?;
    assert!(output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        !stderr.contains("available"),
        "no notice when the cache reports the installed version: {stderr:?}"
    );
    let envelope = parse_envelope(&output);
    assert_eq!(envelope["ok"], serde_json::json!(true));

    Ok(())
}
