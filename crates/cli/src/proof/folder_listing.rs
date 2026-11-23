//! folder_listing: a folder's entries worked out from a repository's paths, for a `checks::RepoReader`.
use checks::{EntryKind, FolderEntry};

/// The entries directly in `folder` (`.` is the top) among `items`, each a repository-relative path with `/` and
/// what its kind is read from. A direct path's kind is `kind_of` of its item, asked only the first time its name is
/// seen; a deeper path makes its first segment a `Folder`. Each name is listed once, in first-seen order, so a
/// submodule, one path with nothing under it, is a `Folder` that lists as empty. `kind_of`'s first error is returned.
/// tn's two readers over a path list (`proof::cover_of`'s and `seam::DiskReader`) list folders through it; the runners
/// crate's private `EntriesReader` (crates/runners/src/cover/entries_reader.rs) holds the same listing; whether one
/// listing moves below cli is Orc's call.
pub(crate) fn folder_listing<'a, T>(
    items: impl IntoIterator<Item = (&'a str, T)>,
    folder: &str,
    kind_of: &dyn Fn(T) -> Result<EntryKind, String>,
) -> Result<Vec<FolderEntry>, String> {
    let prefix = if folder == "." { String::new() } else { format!("{folder}/") };
    let mut listed: Vec<FolderEntry> = Vec::new();
    for (path, item) in items {
        let Some(rest) = path.strip_prefix(&prefix) else {
            continue;
        };
        let (name, deeper) = rest.split_once('/').map_or((rest, false), |(first, _)| (first, true));
        if listed.iter().any(|entry| entry.name == name) {
            continue;
        }
        let kind = if deeper { EntryKind::Folder } else { kind_of(item)? };
        listed.push(FolderEntry { name: name.to_owned(), kind });
    }
    Ok(listed)
}
