//! `folder_listing`: a folder's entries worked out from a repository's paths, for a `checks::RepoReader`.

use checks::{EntryKind, FolderEntry};

/// The entries directly in `folder` (`.` is the top) among `items`, each a repository-relative path with `/` and
/// what its kind is read from. A direct path's kind is `kind_of` of its item, asked only when no earlier path has
/// listed its name; a deeper path makes its first segment a `Folder` without asking. Each name is listed once, in
/// first-seen order. A path equal to `folder` lists nothing, so a submodule (one path, nothing under it) lists as
/// empty. The folder is matched on whole segments: `core` does not take in `corex/a`. `kind_of`'s first error is
/// returned. `EntriesReader` lists its folders through it.
pub fn folder_listing<'a, T>(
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
