//! `nearest_package`: the nearest cargo package at or above a check file's folder.

use crate::has_package::has_package;
use crate::parent_folder::parent_folder;
use crate::read_manifest::read_manifest;
use crate::{CoverError, RepoReader};

/// The first folder, going up from `check_file`'s, whose `Cargo.toml` has a `[package]` table; none is the
/// `CoverError::no_package` error. `outside_members` calls it too, for a run with no workspace above it and no
/// `--manifest-path`.
pub(crate) fn nearest_package(reader: &dyn RepoReader, check_file: &str) -> Result<String, CoverError> {
    let mut folder = parent_folder(check_file);
    loop {
        if read_manifest(reader, folder, has_package)? == Some(true) {
            return Ok(folder.to_owned());
        }
        if folder == "." {
            return Err(CoverError::no_package(format!(
                "no Cargo.toml with a [package] at or above {check_file}: name the package with `package`, -p or \
                 --manifest-path, or use a path cover"
            )));
        }
        folder = parent_folder(folder);
    }
}

#[cfg(test)]
#[path = "nearest_package_tests.rs"]
mod nearest_package_tests;
