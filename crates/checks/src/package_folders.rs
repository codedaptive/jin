//! `package_folders`: the folders of a check's Cargo package and of every package it depends on by path.

use std::collections::BTreeSet;

use crate::find_package::find_package;
use crate::path_closure::path_closure;
use crate::{Check, CoverError, RepoReader};

/// The repository-relative folders, sorted and unique, of the package `find_package` gives for `check` and of every
/// package it depends on by path: its `path_closure`, where a path dependency outside the repository is an error. It
/// runs for any cover and any runner: whoever calls it decides whether the check is cargo's.
///
/// The errors of `find_package` and `path_closure` are returned as they are.
pub(crate) fn package_folders(reader: &dyn RepoReader, check: &Check) -> Result<BTreeSet<String>, CoverError> {
    path_closure(reader, vec![find_package(reader, check)?], false)
}

#[cfg(test)]
#[path = "package_folders_tests.rs"]
mod package_folders_tests;
