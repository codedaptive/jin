//! `path_closure`: the folders of some Cargo packages and of every package they depend on by path.

use std::collections::BTreeSet;

use crate::path_dependencies::path_dependencies;
use crate::read_manifest::read_manifest;
use crate::{CoverError, RepoReader};

/// The repository-relative folders, sorted and unique, of `starts` and of every package they depend on by path,
/// followed through each dependency's own manifest; a cycle ends where it meets a folder already taken. A folder with
/// no `Cargo.toml` git sees is taken with nothing followed from it. A path dependency outside the repository is
/// passed over, neither followed nor taken, when `pass_over_outside` is set (`path_dependencies` says how).
///
/// The errors of `read_manifest` and `path_dependencies` are returned as they are.
pub(crate) fn path_closure(
    reader: &dyn RepoReader,
    starts: Vec<String>,
    pass_over_outside: bool,
) -> Result<BTreeSet<String>, CoverError> {
    let mut taken = BTreeSet::new();
    let mut waiting = starts;
    while let Some(folder) = waiting.pop() {
        if taken.contains(&folder) {
            continue;
        }
        if let Some(deps) = read_manifest(reader, &folder, |manifest| path_dependencies(reader, &folder, manifest, pass_over_outside))? {
            waiting.extend(deps?);
        }
        taken.insert(folder);
    }
    Ok(taken)
}

#[cfg(test)]
#[path = "path_closure_tests.rs"]
mod path_closure_tests;
