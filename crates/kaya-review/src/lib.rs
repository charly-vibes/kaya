//! Root of `kaya-review`: the standalone text-review capability core.
//!
//! Purpose: hold the zero-dependency language machinery and readability
//! metrics that the `kaya` CLI and wasm ports consume.
//!
//! Responsibilities: re-export the public surface of the core modules.
//!
//! Rationale: a standalone crate keeps the capability reusable and
//! wasm-portable without dragging CLI dependencies along.

pub mod language;

pub use language::{Language, LanguageError};
