//! `tracked_manifest`: the `Cargo.toml` a check's `--manifest-path` names, read only when git tracks it.

use toml::de::DeTable;

use crate::parent_folder::parent_folder;
use crate::read_manifest::read_manifest;
use crate::{Check, CoverError, RepoReader};

/// The repository-relative `manifest`, a path `manifest_from_run` gave for `check`, parsed and handed to `read`, whose
/// result is returned.
///
/// Unresolved, naming the check and the path, when git does not track the file: cargo would read it, but jin cannot
/// tell what it holds, so the fix is to track the manifest. Naming it in `outside` would not clear this error, so it
/// is not offered. The errors of `read_manifest` are returned as they are.
pub(crate) fn tracked_manifest<R>(
    reader: &dyn RepoReader,
    check: &Check,
    manifest: &str,
    read: impl FnOnce(&DeTable<'_>) -> R,
) -> Result<R, CoverError> {
    read_manifest(reader, parent_folder(manifest), read)?.ok_or_else(|| {
        CoverError::unresolved(format!(
            "check `{}`: --manifest-path names {manifest}, which git does not track: track the manifest",
            check.id
        ))
    })
}

#[cfg(test)]
#[path = "tracked_manifest_tests.rs"]
mod tracked_manifest_tests;
