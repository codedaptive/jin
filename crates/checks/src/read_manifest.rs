//! `read_manifest`: the `Cargo.toml` of one folder, read through the caller's reader.

use toml::de::DeTable;

use crate::manifest_path::manifest_path;
use crate::{CoverError, EntryKind, RepoReader};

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
    let listing = reader.list_folder(folder).map_err(CoverError::read_failure)?;
    let Some(entry) = listing.into_iter().find(|entry| entry.name == "Cargo.toml") else {
        return Ok(None);
    };
    let path = manifest_path(folder);
    let unreadable = |why: &str, fix: &str| format!("{path} {why}: {fix}");
    let unresolved =
        |why: &str| CoverError::unresolved(unreadable(why, "name the paths in covers, or add them with also"));
    if entry.kind != EntryKind::File {
        return Err(unresolved("is a link or a submodule, not a file, so the package cover cannot read it"));
    }
    let bytes = reader
        .read_file(&path)
        .map_err(|why| {
            CoverError::read_failure(unreadable(
                &format!("could not be read ({why})"),
                "check that git can read the repository, then run again",
            ))
        })?;
    let text = String::from_utf8(bytes).map_err(|_| unresolved("is not UTF-8, so the package cover cannot read it"))?;
    match DeTable::parse(&text) {
        Ok(table) => Ok(Some(read(table.get_ref()))),
        Err(e) => Err(unresolved(&format!("is not valid TOML ({}), so the package cover cannot read it", e.message()))),
    }
}
