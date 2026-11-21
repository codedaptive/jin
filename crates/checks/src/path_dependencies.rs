//! `path_dependencies`: the local packages one cargo manifest depends on by `path`.

use std::collections::BTreeMap;

use toml::de::DeTable;

use crate::manifest_path::manifest_path;
use crate::parent_folder::parent_folder;
use crate::read_manifest::read_manifest;
use crate::resolve_path::resolve_path;
use crate::{CoverError, RepoReader};

const KINDS: [&str; 3] = ["dependencies", "dev-dependencies", "build-dependencies"];

/// A workspace's folder, and the `path` of each of its `[workspace.dependencies]` that has one, by name.
type Workspace = (String, BTreeMap<String, String>);

/// The repository-relative folders (`.` is the top) of the packages `manifest` (the `Cargo.toml` at `folder`)
/// depends on by path, in `[dependencies]`, `[dev-dependencies]`, `[build-dependencies]` and each of those under
/// `[target.<cfg>]`.
///
/// A dependency's `path` is taken from `folder`. One with `workspace = true` takes its `path` from
/// `[workspace.dependencies]` of the nearest `Cargo.toml` at or above `folder` that has a `[workspace]`, from that
/// workspace's folder; with no such entry, or no `path` in it, it is not local and is skipped, as is a registry or
/// git dependency. A path outside the repository, or one where git sees no `Cargo.toml`, is unresolved, naming it.
/// The reader failing to list a dependency's folder is a read failure carrying the reader's text as it is; an error
/// reading a `Cargo.toml` at or above `folder` while looking for the workspace is returned as `read_manifest` gave it.
pub(crate) fn path_dependencies(
    reader: &dyn RepoReader,
    folder: &str,
    manifest: &DeTable<'_>,
) -> Result<Vec<String>, CoverError> {
    let named = |name: &str, what: &str| {
        CoverError::unresolved(format!("the path dependency `{name}` of {} {what}", manifest_path(folder)))
    };
    let mut workspace = None;
    let mut found = Vec::new();
    for (name, dep) in dependency_tables(manifest).into_iter().flat_map(|deps| deps.iter()) {
        let (name, Some(dep)) = (name.get_ref().as_ref(), dep.get_ref().as_table()) else {
            continue;
        };
        let local = if dep.get("workspace").and_then(|w| w.get_ref().as_bool()) == Some(true) {
            if workspace.is_none() {
                workspace = Some(nearest_workspace(reader, folder)?);
            }
            workspace.iter().flatten().find_map(|(root, paths)| Some((root.as_str(), paths.get(name)?.as_str())))
        } else {
            str_at(dep, "path").map(|path| (folder, path))
        };
        let Some((base, path)) = local else {
            continue;
        };
        let dep_folder = resolve_path(base, path, false, 0)
            .map_err(|_| named(name, "is outside the repository: use a path cover, and name it in outside"))?;
        if !reader.list_folder(&dep_folder).map_err(CoverError::read_failure)?.iter().any(|entry| entry.name == "Cargo.toml") {
            let fix = "name the paths in covers, or add them with also";
            return Err(named(name, &format!("has no {} git sees: {fix}", manifest_path(&dep_folder))));
        }
        found.push(dep_folder);
    }
    Ok(found)
}

/// The manifest's dependency tables, its own and those under each `[target.<cfg>]`.
fn dependency_tables<'m, 'i>(manifest: &'m DeTable<'i>) -> Vec<&'m DeTable<'i>> {
    let targets = manifest.get("target").and_then(|t| t.get_ref().as_table());
    let cfgs = targets.into_iter().flat_map(|t| t.values()).filter_map(|cfg| cfg.get_ref().as_table());
    std::iter::once(manifest)
        .chain(cfgs)
        .flat_map(|table| KINDS.iter().filter_map(|kind| table.get(*kind)?.get_ref().as_table()))
        .collect()
}

/// The nearest `Cargo.toml` at or above `folder` with a `[workspace]` table.
fn nearest_workspace(reader: &dyn RepoReader, folder: &str) -> Result<Option<Workspace>, CoverError> {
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
        Some((name.get_ref().to_string(), str_at(dep.get_ref().as_table()?, "path")?.to_owned()))
    });
    Some(paths.collect())
}

fn str_at<'t>(table: &'t DeTable<'_>, key: &str) -> Option<&'t str> {
    table.get(key)?.get_ref().as_str()
}
