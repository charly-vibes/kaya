//! Ledger shape commands: bootstrap the ledger and report its state.
//!
//! Responsibilities: hold `cmd_init`, which creates the ledger unless a
//! non-ledger file shadows it, and `cmd_status`, the single streaming pass
//! that reports event count, size, digest, replay integrity, and pending
//! proposals, with its line-counting and proposal-capping helpers.
//!
//! Rationale: both commands read or create the ledger without replaying it,
//! so their helpers stay together and out of the replay-grade command
//! families.

use std::fs::{self, OpenOptions};
use std::io::ErrorKind;

use kaya::envelope::Envelope;
use kaya::event::parse_line;
use kaya::promotion::{PROPOSAL_BUDGET, PromotionState, cap_proposals};
use serde_json::json;

use crate::{Failure, KAYA_DIR, LEDGER_PATH, failure, promotion_failure};

pub(crate) fn cmd_init() -> Result<Envelope, Failure> {
    fs::create_dir_all(KAYA_DIR)
        .map_err(|err| failure("ledger-io", format!("failed to create {KAYA_DIR}: {err}")))?;
    let created = match OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(LEDGER_PATH)
    {
        Ok(_) => true,
        Err(err) if err.kind() == ErrorKind::AlreadyExists => {
            ensure_ledger_is_regular_file()?;
            false
        }
        Err(err) => {
            return Err(failure(
                "ledger-io",
                format!("failed to create {LEDGER_PATH}: {err}"),
            ));
        }
    };
    Ok(Envelope::ok(
        "init",
        json!({ "ledger": LEDGER_PATH, "created": created }),
    ))
}

/// Reject a pre-existing path that shadows the ledger but is not a regular file.
fn ensure_ledger_is_regular_file() -> Result<(), Failure> {
    match fs::metadata(LEDGER_PATH) {
        Ok(metadata) if metadata.is_file() => Ok(()),
        Ok(_) => Err(not_a_file()),
        // A dangling symlink exists but resolves to no regular file.
        Err(err) if err.kind() == ErrorKind::NotFound => Err(not_a_file()),
        Err(err) => Err(failure(
            "ledger-io",
            format!("failed to inspect {LEDGER_PATH}: {err}"),
        )),
    }
}

fn not_a_file() -> Failure {
    failure(
        "not-a-file",
        format!(
            "{LEDGER_PATH} exists but is not a regular ledger file; \
             move it aside and rerun `kaya init`"
        ),
    )
}

pub(crate) fn cmd_status() -> Result<Envelope, Failure> {
    let shape = kaya::ledger::shape().map_err(|err| match err {
        kaya::ledger::ShapeError::MissingLedger(_) => failure("missing-ledger", err.to_string()),
        kaya::ledger::ShapeError::Io { .. } => failure("ledger-io", err.to_string()),
    })?;
    Ok(Envelope::ok(
        "status",
        json!({
            "ledger": LEDGER_PATH,
            "events": shape.events,
            "blank_lines": shape.blank_lines,
            "bytes": shape.bytes,
            "digest": shape.digest,
            "replay_integrity": shape.replay_integrity,
            "pending_proposals": pending_proposals()?,
        }),
    ))
}

/// Count assertions awaiting human approval, capped at `PROPOSAL_BUDGET`
/// (ranked and capped per `pending_proposals_bounded`, never surfaced whole).
///
/// Status stays a cheap, non-failing read: lines that do not parse as
/// `kaya.event/v0` records are skipped here and reported by the commands
/// that actually replay the ledger. Only when a well-formed promotion record
/// contradicts the promotion rules does status surface the refusal.
fn pending_proposals() -> Result<usize, Failure> {
    let bytes = match fs::read(LEDGER_PATH) {
        Ok(bytes) => bytes,
        Err(err) if err.kind() == ErrorKind::NotFound => return Ok(0),
        Err(err) => {
            return Err(failure(
                "ledger-io",
                format!("failed to read {LEDGER_PATH}: {err}"),
            ));
        }
    };
    let mut events = Vec::new();
    for line in bytes.split(|byte| *byte == b'\n') {
        let Ok(text) = std::str::from_utf8(line) else {
            continue;
        };
        if let Ok(event) = parse_line(text) {
            events.push(event);
        }
    }
    PromotionState::from_events(&events)
        .map(|state| cap_proposals(&state.assertions, PROPOSAL_BUDGET).len())
        .map_err(promotion_failure)
}
