//! File helpers shared by the publication build and its plan.
//!
//! Purpose: give every read, write, and rename one error shape.
//! Responsibilities: read text and bytes treating absence as absence, write
//! beside the target through the fleet-hardened `genesis::fs` staging +
//! rename, and render projection and io failures as labeled publication
//! refusals naming the file.
//! Rationale: the build writes only through one atomic path, so a reader of
//! the tree sees previous bytes or complete new ones — never a truncated
//! page, and no concurrent build clobbers another's staging file.

use std::fs;
use std::io;
use std::path::Path;

use crate::projection::ProjectionError;

use super::error::PublicationError;
use super::vocabulary::LABEL_IO;

/// Read a page, treating an absent file as an absent document.
pub(super) fn read_text(path: &Path) -> Result<Option<String>, PublicationError> {
    match fs::read_to_string(path) {
        Ok(document) => Ok(Some(document)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(PublicationError::io("read", path, error)),
    }
}

/// Read a target byte-for-byte, treating an absent file as absent bytes.
pub(super) fn read_bytes(path: &Path) -> Result<Option<Vec<u8>>, PublicationError> {
    match fs::read(path) {
        Ok(bytes) => Ok(Some(bytes)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(PublicationError::io("read", path, error)),
    }
}

/// Write `bytes` beside `path` and rename them into place.
///
/// The rename is the only visible step: a reader of the tree sees the previous
/// bytes or the complete new ones, never a truncated file.
pub(super) fn write_atomic(path: &Path, bytes: &[u8]) -> Result<(), PublicationError> {
    genesis::fs::atomic_write(path, bytes).map_err(|error| match error {
        genesis::fs::FsError::Io(io) => PublicationError::io("write", path, io),
        other => PublicationError::new(
            LABEL_IO,
            format!("failed to write \"{}\": {other}", path.display()),
        ),
    })
}

/// Render a managed-block refusal as a publication refusal naming the file.
pub(super) fn compose_error(path: &Path, error: ProjectionError) -> PublicationError {
    PublicationError::new(
        LABEL_IO,
        format!(
            "failed to manage \"{}\": {}: {}",
            path.display(),
            error.label,
            error.message
        ),
    )
}

#[cfg(test)]
mod write_atomic_tests {
    use super::*;

    /// The staging path is not the fixed `<target>.tmp` sibling: a sentinel
    /// file a concurrent build (or any writer) left there survives the
    /// write, because staging happens at a uniquely named sibling instead.
    #[test]
    fn staging_never_uses_the_fixed_tmp_sibling() -> Result<(), Box<dyn std::error::Error>> {
        let dir = tempfile::tempdir()?;
        let target = dir.path().join("index.md");
        fs::write(&target, b"old")?;
        let fixed_tmp = dir.path().join("index.md.tmp");
        fs::write(&fixed_tmp, b"sentinel")?;

        write_atomic(&target, b"new")?;

        assert_eq!(
            fs::read_to_string(&target)?,
            "new",
            "the write itself still lands atomically"
        );
        assert_eq!(
            fs::read_to_string(&fixed_tmp)?,
            "sentinel",
            "a writer occupying the fixed .tmp sibling must not be clobbered"
        );

        Ok(())
    }
}
