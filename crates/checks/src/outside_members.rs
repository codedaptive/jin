//! `outside_members`: the manifests of the workspace members a cargo check's package does not depend on.

use crate::manifest_path::manifest_path;
use crate::member_folders::member_folders;
use crate::package_folders::package_folders;
use crate::read_manifest::read_manifest;
use crate::top::Top;
use crate::{Check, CoverError, RepoReader};

/// The `Cargo.toml` paths, sorted and unique, of the workspace members `check`'s Cargo package does not depend on
/// (spec s8, the learning run): cargo reads them to find its way through the workspace, so they are not inputs of
/// the check.
///
/// Empty when the check's runner is not cargo (the notion is cargo's), when the repository has no top `Cargo.toml`,
/// or when the top names no members (`member_folders` of its `workspace.members` minus `workspace.exclude`); the
/// package is not looked for then. Otherwise the package and its path dependencies are `package_folders` of the
/// check, for any cover, and a member is listed when its folder is none of them, by exact folder (a package at the
/// top, `.`, does not take the members under it). The top `Cargo.toml` is never listed: it holds the workspace, so
/// it is an input of every member's build.
///
/// The errors of `read_manifest` reading the top `Cargo.toml` (the package cover's wording), of `member_folders` and
/// of `package_folders` are returned as they are.
pub fn outside_members(check: &Check, reader: &dyn RepoReader) -> Result<Vec<String>, CoverError> {
    if check.runner.as_deref() != Some("cargo") {
        return Ok(Vec::new());
    }
    let Some(top) = read_manifest(reader, ".", Top::from_manifest)? else {
        return Ok(Vec::new());
    };
    let members = member_folders(reader, &top.members, &top.exclude)?;
    if members.is_empty() {
        return Ok(Vec::new());
    }
    let taken = package_folders(reader, check)?;
    let mut outside: Vec<String> = members
        .iter()
        .filter(|folder| folder.as_str() != "." && !taken.contains(folder.as_str()))
        .map(|folder| manifest_path(folder))
        .collect();
    outside.sort();
    outside.dedup();
    Ok(outside)
}
