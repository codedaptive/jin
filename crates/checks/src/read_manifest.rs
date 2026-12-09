//! `read_manifest`: the `Cargo.toml` of one folder, read through the caller's reader.

use toml::de::DeTable;

use crate::manifest_file::MANIFEST_FILE;
use crate::read_toml_file::read_toml_file;
use crate::{CoverError, RepoReader};

/// The `Cargo.toml` at the repository-relative `folder` (`.` is the top), parsed and handed to `read`, whose result
/// is returned; `None` when the folder's listing has no `Cargo.toml`. The parsed table borrows the text the reader
/// gave, so it lives only for the call to `read`.
///
/// The reader failing to list `folder` is a read failure carrying the reader's text as it is; failing to read the
/// file is a read failure naming the file and saying to check that git can read the repository and run again. A
/// `Cargo.toml` that is a link or a submodule rather than a file, is not UTF-8, or is not valid TOML is unresolved,
/// naming the file and the cover fix.
pub(crate) fn read_manifest<R>(
    reader: &dyn RepoReader,
    folder: &str,
    read: impl FnOnce(&DeTable<'_>) -> R,
) -> Result<Option<R>, CoverError> {
    let fix = "name the paths in covers, or add them with also";
    read_toml_file(reader, folder, MANIFEST_FILE, "the package cover", fix, read)
}

#[cfg(test)]
#[path = "read_manifest_tests.rs"]
mod read_manifest_tests;
