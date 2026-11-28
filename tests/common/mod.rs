//! Shared integration-test helpers.
//!
//! Single source for the binary runner, envelope parsing, the success-shape
//! assertion and content hashes; each suite uses the subset it needs.

// Shared across suites; every binary includes the whole module but uses a
// subset.
#![allow(dead_code)]

use assert_cmd::Command;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::path::Path;
use std::process::Output;
use tempfile::TempDir;

/// Run the `kaya` binary with `root` as its working directory.
///
/// The scratch cache is pinned to `root` so failing invocations never
/// record into the developer's real cache.
pub fn kaya_dir(root: &Path) -> Command {
    let mut command = Command::cargo_bin("kaya").expect("kaya binary is built");
    command.current_dir(root);
    command.env("XDG_CACHE_HOME", root);
    command
}

/// Run the `kaya` binary in a scratch directory.
pub fn kaya(dir: &TempDir) -> Command {
    kaya_dir(dir.path())
}

/// Parse an envelope the `kaya` binary printed.
pub fn parse_envelope(output: &Output) -> Value {
    serde_json::from_slice(&output.stdout).unwrap_or_else(|err| {
        panic!(
            "expected one JSON envelope on stdout ({err}); stderr: {}",
            String::from_utf8_lossy(&output.stderr)
        )
    })
}

/// Assert the success envelope's stable outer shape.
pub fn assert_success_envelope(envelope: &Value) {
    assert_eq!(envelope["ok"], json!(true));
    assert_eq!(envelope["envelope_version"], json!("0.1"));
    assert_eq!(envelope["cli_version"], json!(env!("CARGO_PKG_VERSION")));
    assert_eq!(envelope["warnings"], json!([]));
    assert_eq!(envelope["hints"], json!([]));
    assert_eq!(envelope["meta"], json!({}));
    assert!(
        !envelope
            .as_object()
            .expect("envelope is a JSON object")
            .contains_key("error"),
        "success envelopes omit the error field"
    );
}

/// SHA-256 of `bytes`, lowercase hex.
pub fn sha256_hex(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}
