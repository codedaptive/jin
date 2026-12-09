//! `cargo_packages`: the Cargo packages the top `Cargo.toml` of a repository names.

use crate::cargo_package::CargoPackage;
use crate::manifest_file::MANIFEST_FILE;
use crate::member_folders::member_folders;
use crate::proposal_text::{PROPOSAL_FIX, PROPOSAL_READER};
use crate::read_cargo_package::read_cargo_package;
use crate::read_toml_file::read_toml_file;
use crate::top::Top;
use crate::{CoverError, RepoReader};

/// The packages of the repository's top `Cargo.toml`, sorted by name; `None` when the top has no `Cargo.toml`.
///
/// They are the top's own package when it has a `[package]` table, and the folders its `workspace.members` name minus
/// `workspace.exclude` (`member_folders`). Each package folder is read once by `read_cargo_package`; the top
/// `Cargo.toml` is also read first here, for its `[package]` and workspace tables. Only the string items of
/// `members` and `exclude` are used, and a missing list is empty. No other `Cargo.toml` is read: repositories keep
/// deliberately broken manifests as fixtures. A top `Cargo.toml` that cannot be read as TOML is unresolved, naming it;
/// the errors of `member_folders` and `read_cargo_package` are returned as they are.
pub(crate) fn cargo_packages(reader: &dyn RepoReader) -> Result<Option<Vec<CargoPackage>>, CoverError> {
    let Some(top) = read_toml_file(reader, ".", MANIFEST_FILE, PROPOSAL_READER, PROPOSAL_FIX, Top::from_manifest)? else {
        return Ok(None);
    };
    let mut folders = member_folders(reader, &top.members, &top.exclude)?;
    if top.package && !folders.iter().any(|folder| folder == ".") {
        folders.push(".".to_owned());
    }
    let mut packages =
        folders.iter().map(|folder| read_cargo_package(reader, folder)).collect::<Result<Vec<_>, _>>()?;
    packages.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(Some(packages))
}

#[cfg(test)]
#[path = "cargo_packages_tests.rs"]
mod cargo_packages_tests;
