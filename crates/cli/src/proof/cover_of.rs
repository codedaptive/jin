//! cover_of: the entries a check covers out of every entry git sees in its folder.
use checks::{package_cover, Check, Cover, EntryKind, FolderEntry, RepoReader};
use receipts::{check_cover_paths, CoverEntry, EntryContent};

use super::pinning_for;

/// The entries of `entries` (every entry git sees, as `runners::cover::read_covered_code` reads them) that `check`
/// covers, in the given order, before receipts applies the ignore and also rules. The covered-code hash comes from
/// the runners crate; this subset only names which files changed since a receipt, so it must be the set that hash
/// was taken over, which `check_status` checks before it names any. The paths are receipts' `check_cover_paths`
/// with `pinning_for`'s files, `/`-bounded; none (the whole repository) covers every entry, submodules included. A
/// package cover is first resolved to its paths by `checks::package_cover`, read from `entries`, and then covered
/// as those paths are: a package at the top of the repository is the whole repository. The resolver's error (a
/// runner other than cargo, a package it cannot find) is returned as it is. The check's results file is never
/// covered: the run writes it, so it is output, not code.
pub fn cover_of(check: &Check, entries: &[CoverEntry]) -> Result<Vec<CoverEntry>, String> {
    let pinning = pinning_for(check);
    let paths = match &check.cover {
        Cover::Package(_) => {
            let package = package_cover(check, &EntriesReader(entries))?;
            check_cover_paths(&Check { cover: Cover::Paths(package), ..check.clone() }, &pinning)
        }
        Cover::Repository | Cover::Paths(_) => check_cover_paths(check, &pinning),
    };
    Ok(entries
        .iter()
        .filter(|entry| check.results.as_deref() != Some(entry.path.as_str()))
        .filter(|entry| paths.as_ref().is_none_or(|paths| paths.iter().any(|base| at_or_under(&entry.path, base))))
        .cloned()
        .collect())
}

/// `/`-bounded: `src` covers `src` and `src/a`, not `srcx`. `""` and `"."` are the top of the repository, as the
/// runners crate reads them, which holds every path (a `"."` in `also` reaches here).
fn at_or_under(path: &str, base: &str) -> bool {
    let base = base.trim_end_matches('/');
    base.is_empty()
        || base == "."
        || path.strip_prefix(base).is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
}

/// The folder's entries as a repository for `package_cover`: a folder's listing is worked out from the paths, an
/// entry directly in it listed with its own kind and a deeper one making its first segment a `Folder`. A submodule
/// is a `Folder` that lists as empty, since no entry sits under it.
struct EntriesReader<'a>(&'a [CoverEntry]);

impl RepoReader for EntriesReader<'_> {
    fn read_file(&self, path: &str) -> Result<Vec<u8>, String> {
        match self.0.iter().find(|entry| entry.path == path).map(|entry| &entry.content) {
            Some(EntryContent::File { bytes, .. }) => Ok(bytes.clone()),
            _ => Err(format!("no file at {path}")),
        }
    }

    fn list_folder(&self, folder: &str) -> Result<Vec<FolderEntry>, String> {
        let prefix = if folder == "." { String::new() } else { format!("{folder}/") };
        let mut listed: Vec<FolderEntry> = Vec::new();
        for entry in self.0 {
            let Some(rest) = entry.path.strip_prefix(&prefix) else {
                continue;
            };
            let (name, kind) = match rest.split_once('/') {
                Some((first, _)) => (first, EntryKind::Folder),
                None => (rest, kind_of(&entry.content)),
            };
            if !listed.iter().any(|listed| listed.name == name) {
                listed.push(FolderEntry { name: name.to_owned(), kind });
            }
        }
        Ok(listed)
    }
}

fn kind_of(content: &EntryContent) -> EntryKind {
    match content {
        EntryContent::File { .. } => EntryKind::File,
        EntryContent::Link { .. } => EntryKind::Link,
        EntryContent::Submodule { .. } => EntryKind::Folder,
    }
}
