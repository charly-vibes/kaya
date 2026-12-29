//! Portability pins for the `kaya-review` crate.
//!
//! Purpose: pin, host-side, the structural precondition behind the
//! wasm-portability scenario — the crate ships zero dependencies, so the
//! single-target `cargo check` (the `just wasm-check` gate) has nothing to
//! drag along.
//!
//! Responsibilities: assert the manifest declares no `[dependencies]` and no
//! `[dev-dependencies]` sections.
//!
//! Rationale: a dependency sneaking in is the one way the portability
//! guarantee dies quietly; this pin fails the suite the commit that adds it.

#![allow(unused_doc_comments)]

use std::include_str;

/// The manifest is the portability contract: zero dependencies, zero
/// dev-dependencies.
#[test]
fn manifest_declares_zero_dependencies() {
    let manifest = include_str!("../crates/kaya-review/Cargo.toml");
    /// Any dependency section at all would pull a non-Rust-target crate in.
    assert!(
        !manifest.contains("[dependencies]"),
        "kaya-review must stay zero-dependency (wasm portability)"
    );
    assert!(
        !manifest.contains("[dev-dependencies]"),
        "kaya-review must keep even its tests dependency-free"
    );
}
