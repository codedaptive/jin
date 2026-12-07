//! `read_toml_file`: one TOML file of one folder, read through the caller's reader.

use toml::de::DeTable;

use crate::folder_file::folder_file;
use crate::read_repo_file::read_repo_file;
use crate::{CoverError, EntryKind, RepoReader};

/// The file `name` at the repository-relative `folder` (`.` is the top), parsed as TOML and handed to `read`, whose
/// result is returned; `None` when the folder's listing has no entry `name`. The parsed table borrows the text the
/// reader gave, so it lives only for the call to `read`.
///
/// The caller supplies `reader_name`, what reads the file, and `fix`, what the user does when the file cannot be read
/// as TOML. The reader failing to list `folder` is a read failure carrying the reader's text as it is; failing to
/// read the file is `read_repo_file`'s read failure, naming the file. A file that is a link or a submodule rather
/// than a file, is not UTF-8, or is not valid TOML is unresolved: "{path} {why}, so {reader_name} cannot read it:
/// {fix}".
pub(crate) fn read_toml_file<R>(
    reader: &dyn RepoReader,
    folder: &str,
    name: &str,
    reader_name: &str,
    fix: &str,
    read: impl FnOnce(&DeTable<'_>) -> R,
) -> Result<Option<R>, CoverError> {
    let listing = reader.list_folder(folder).map_err(CoverError::read_failure)?;
    let Some(entry) = listing.into_iter().find(|entry| entry.name == name) else {
        return Ok(None);
    };
    let path = folder_file(folder, name);
    let unresolved =
        |why: &str| CoverError::unresolved(format!("{path} {why}, so {reader_name} cannot read it: {fix}"));
    if entry.kind != EntryKind::File {
        return Err(unresolved("is a link or a submodule, not a file"));
    }
    let text = String::from_utf8(read_repo_file(reader, &path)?).map_err(|_| unresolved("is not UTF-8"))?;
    match DeTable::parse(&text) {
        Ok(table) => Ok(Some(read(table.get_ref()))),
        Err(e) => Err(unresolved(&format!("is not valid TOML ({})", e.message()))),
    }
}

#[cfg(test)]
#[path = "read_toml_file_tests.rs"]
mod read_toml_file_tests;
