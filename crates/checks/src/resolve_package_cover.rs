//! `resolve_package_cover`: the repository paths a cargo check's `covers = "package"` stands for, with an error that
//! says whether the reader failed.

use crate::is_never_covered::is_never_covered;
use crate::package_folders::package_folders;
use crate::{Check, Cover, CoverError, EntryKind, FolderEntry, RepoReader};

/// The repository-relative paths, sorted and unique, that `check`'s package cover stands for, read through
/// `reader`: the folders `package_folders` gives (the package that holds its tests and every package it depends on by
/// path, followed through each dependency's own manifest), and every file or link at the top of the repository
/// except `.md` files (the name ending in `.md` in any case) and `jin.toml`.
///
/// A package at the top of the repository (folder `.`) stands for the whole repository. The runner's pinning files,
/// `also` and `starts` are not added here: the caller adds them. There is no fall-back to the whole repository.
///
/// A read failure (`CoverError::is_read_failure`) is the reader failing: a `Cargo.toml` it could not read, named
/// with the fix to check that git can read the repository and run again, or a folder it could not list, carrying the
/// reader's text as it is. Every other error is unresolved: a check without a package cover, a check whose runner is
/// not cargo, a manifest that is a link or submodule, not UTF-8 or not valid TOML, a package that cannot be found or
/// is in two folders, a `--manifest-path` git does not track, or a path dependency outside the repository or without
/// a `Cargo.toml` (all but the first name the fix). With a cover that names its package (`package = "x"`), the run
/// command is read only for its `--manifest-path`, which is then read (`find_package`): an untracked one is the error
/// above, and a tracked one that cannot be read or parsed gives the read's error (a read failure, or a manifest that
/// is not a file, not UTF-8 or not valid TOML). With a cover that names none, these
/// faults of the command are unresolved too: an option with no value, two different packages or manifests, a
/// manifest that is absolute, outside the repository or not a `Cargo.toml`, and a manifest with no `[package]` when
/// no `-p` or `--package` names the package.
pub fn resolve_package_cover(check: &Check, reader: &dyn RepoReader) -> Result<Vec<String>, CoverError> {
    if !matches!(check.cover, Cover::Package(_)) {
        return Err(CoverError::unresolved(format!("check `{}` does not have covers = \"package\"", check.id)));
    }
    if check.runner.as_deref() != Some("cargo") {
        return Err(CoverError::unresolved(format!(
            "check `{}` has covers = \"package\", which only the cargo runner can read: use a path cover",
            check.id
        )));
    }
    let mut taken = package_folders(reader, check)?;
    let top = reader.list_folder(".").map_err(CoverError::read_failure)?;
    taken.extend(top.into_iter().filter(is_top_level_kept).map(|entry| entry.name));
    Ok(taken.into_iter().collect())
}

fn is_top_level_kept(entry: &FolderEntry) -> bool {
    matches!(entry.kind, EntryKind::File | EntryKind::Link)
        && !entry.name.to_ascii_lowercase().ends_with(".md")
        && !is_never_covered(&entry.name)
}

#[cfg(test)]
#[path = "resolve_package_cover_tests.rs"]
mod resolve_package_cover_tests;
