//! `package_folders`: the folders of a check's Cargo package and of every package it depends on by path.

use std::collections::BTreeSet;

use crate::find_package::find_package;
use crate::path_dependencies::path_dependencies;
use crate::read_manifest::read_manifest;
use crate::{Check, CoverError, RepoReader};

/// The repository-relative folders, sorted and unique, of the package `find_package` gives for `check` and of every
/// package it depends on by path, followed through each dependency's own manifest; a cycle ends where it meets a
/// folder already taken. It runs for any cover and any runner: whoever calls it decides whether the check is cargo's.
///
/// The errors of `find_package`, `read_manifest` and `path_dependencies` are returned as they are.
pub(crate) fn package_folders(reader: &dyn RepoReader, check: &Check) -> Result<BTreeSet<String>, CoverError> {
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
    Ok(taken)
}
