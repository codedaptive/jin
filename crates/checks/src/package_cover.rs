//! `package_cover`: the repository paths a cargo check's `covers = "package"` stands for.

use std::collections::BTreeSet;

use crate::find_package::find_package;
use crate::path_dependencies::path_dependencies;
use crate::read_manifest::read_manifest;
use crate::{Check, Cover, EntryKind, FolderEntry, RepoReader};

/// The repository-relative paths, sorted and unique, that `check`'s package cover stands for, read through
/// `reader`: the folder of the package that holds its tests, the folder of every package it depends on by path,
/// followed through each dependency's own manifest (a cycle ends where it meets a folder already taken), and every
/// file or link at the top of the repository whose name does not end in `.md` (in any case).
///
/// A package at the top of the repository (folder `.`) stands for the whole repository. The runner's pinning files,
/// `also` and `starts` are not added here: the caller adds them. A check without a package cover, a check whose
/// runner is not cargo, a manifest that cannot be read, a package that cannot be found, or a path dependency outside
/// the repository or without a `Cargo.toml` is an error (all but the first name the fix); a listing error from
/// `reader` is passed on as it is, and a read error is named with its manifest and the fix. There is no fall-back
/// to the whole repository.
pub fn package_cover(check: &Check, reader: &dyn RepoReader) -> Result<Vec<String>, String> {
    if !matches!(check.cover, Cover::Package(_)) {
        return Err(format!("check `{}` does not have covers = \"package\"", check.id));
    }
    if check.runner.as_deref() != Some("cargo") {
        return Err(format!(
            "check `{}` has covers = \"package\", which only the cargo runner can read: use a path cover",
            check.id
        ));
    }
    let mut taken = BTreeSet::new();
    let mut waiting = vec![find_package(reader, check)?];
    while let Some(folder) = waiting.pop() {
        if taken.contains(&folder) {
            continue;
        }
        if let Some(deps) = read_manifest(reader, &folder, |manifest| path_dependencies(reader, &folder, manifest))? {
            waiting.extend(deps?);
        }
        taken.insert(folder);
    }
    taken.extend(reader.list_folder(".")?.into_iter().filter(is_top_level_kept).map(|entry| entry.name));
    Ok(taken.into_iter().collect())
}

fn is_top_level_kept(entry: &FolderEntry) -> bool {
    matches!(entry.kind, EntryKind::File | EntryKind::Link) && !entry.name.to_ascii_lowercase().ends_with(".md")
}
