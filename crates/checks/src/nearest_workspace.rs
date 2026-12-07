//! `nearest_workspace`: the Cargo workspace that holds a folder.

use std::collections::BTreeMap;

use toml::de::DeTable;

use crate::parent_folder::parent_folder;
use crate::read_manifest::read_manifest;
use crate::{CoverError, RepoReader};

/// A workspace's folder, and the `path` of each of its `[workspace.dependencies]` that has one, by name.
type Workspace = (String, BTreeMap<String, String>);

/// The nearest `Cargo.toml` at or above the repository-relative `folder` (`folder`'s own first) with a `[workspace]`
/// table, as cargo finds the workspace of a manifest, as a `Workspace`. `None` when no `Cargo.toml` up to the top has one.
///
/// The errors of `read_manifest` reading each `Cargo.toml` on the way are returned as they are.
pub(crate) fn nearest_workspace(reader: &dyn RepoReader, folder: &str) -> Result<Option<Workspace>, CoverError> {
    let mut folder = folder;
    loop {
        if let Some(Some(paths)) = read_manifest(reader, folder, workspace_paths)? {
            return Ok(Some((folder.to_owned(), paths)));
        }
        if folder == "." {
            return Ok(None);
        }
        folder = parent_folder(folder);
    }
}

/// `None` when the manifest has no `[workspace]` table.
fn workspace_paths(manifest: &DeTable<'_>) -> Option<BTreeMap<String, String>> {
    let workspace = manifest.get("workspace")?.get_ref().as_table()?;
    let members = workspace.get("dependencies").and_then(|deps| deps.get_ref().as_table());
    let paths = members.into_iter().flat_map(|deps| deps.iter()).filter_map(|(name, dep)| {
        let path = dep.get_ref().as_table()?.get("path")?.get_ref().as_str()?;
        Some((name.get_ref().to_string(), path.to_owned()))
    });
    Some(paths.collect())
}

#[cfg(test)]
#[path = "nearest_workspace_tests.rs"]
mod nearest_workspace_tests;
