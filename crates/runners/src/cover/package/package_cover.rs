//! `package_cover`: the repository paths a cargo check's `covers = "package"` stands for.

use std::collections::BTreeSet;

use checks::Check;
use receipts::{CoverEntry, EntryContent};

use super::find_package::find_package;
use super::path_dependencies::path_dependencies;
use super::read_manifest::read_manifest;

/// The repository-relative paths, sorted, that `check`'s package cover stands for: the folder of the package that
/// holds its tests (`find_package`), the folder of every package it depends on by path, followed through each
/// dependency's own manifest (a cycle ends where it meets a folder already taken), and every file or link at the
/// top of the repository whose name does not end in `.md` (in any case).
///
/// A package at the top of the repository (folder `""`) stands for the whole repository. A path outside these
/// that a test's source names by a relative path is not found here: the check names it in `also`. A check whose
/// runner is not cargo, a manifest that cannot be read, or a package that cannot be found is an error naming the
/// fix; there is no fall-back to the whole repository.
pub(crate) fn package_cover(entries: &[CoverEntry], check: &Check) -> Result<Vec<String>, String> {
    if check.runner.as_deref() != Some("cargo") {
        return Err(format!(
            "check `{}` has covers = \"package\", which only the cargo runner can read: use a path cover",
            check.id
        ));
    }
    let mut taken = BTreeSet::new();
    let mut waiting = vec![find_package(entries, check)?];
    while let Some(folder) = waiting.pop() {
        if taken.contains(&folder) {
            continue;
        }
        if let Some(manifest) = read_manifest(entries, &folder)? {
            waiting.extend(path_dependencies(entries, &folder, &manifest)?);
        }
        taken.insert(folder);
    }
    taken.extend(entries.iter().filter(|entry| is_top_level_kept(entry)).map(|entry| entry.path.clone()));
    Ok(taken.into_iter().collect())
}

fn is_top_level_kept(entry: &CoverEntry) -> bool {
    !entry.path.contains('/')
        && matches!(entry.content, EntryContent::File { .. } | EntryContent::Link { .. })
        && !entry.path.to_ascii_lowercase().ends_with(".md")
}
