//! `read_manifest`: the `Cargo.toml` of one folder, read through the caller's reader.

use toml::de::DeTable;

use crate::manifest_path::manifest_path;
use crate::{EntryKind, RepoReader};

/// The `Cargo.toml` at the repository-relative `folder` (`.` is the top), parsed and handed to `read`, whose result
/// is returned; `None` when the folder's listing has no `Cargo.toml`. The parsed table borrows the text the reader
/// gave, so it lives only for the call to `read`. An error names the file and the fix when it is a link or a
/// submodule rather than a file, cannot be read, is not UTF-8, or is not valid TOML.
pub(crate) fn read_manifest<R>(
    reader: &dyn RepoReader,
    folder: &str,
    read: impl FnOnce(&DeTable<'_>) -> R,
) -> Result<Option<R>, String> {
    let Some(entry) = reader.list_folder(folder)?.into_iter().find(|entry| entry.name == "Cargo.toml") else {
        return Ok(None);
    };
    let path = manifest_path(folder);
    let unreadable = |why: &str| format!("{path} {why}: name the paths in covers, or add them with also");
    if entry.kind != EntryKind::File {
        return Err(unreadable("is a link or a submodule, not a file, so the package cover cannot read it"));
    }
    let bytes = reader.read_file(&path).map_err(|why| unreadable(&format!("could not be read ({why})")))?;
    let text = String::from_utf8(bytes).map_err(|_| unreadable("is not UTF-8, so the package cover cannot read it"))?;
    match DeTable::parse(&text) {
        Ok(table) => Ok(Some(read(table.get_ref()))),
        Err(e) => Err(unreadable(&format!("is not valid TOML ({}), so the package cover cannot read it", e.message()))),
    }
}
