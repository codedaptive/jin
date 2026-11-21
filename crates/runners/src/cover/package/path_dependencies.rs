//! `path_dependencies`: the local packages one cargo manifest depends on by `path`.

use receipts::CoverEntry;
use toml::de::DeTable;

use super::join_path::join_path;
use super::read_manifest::read_manifest;

const KINDS: [&str; 3] = ["dependencies", "dev-dependencies", "build-dependencies"];

/// The repository-relative folders of the packages `manifest` (the `Cargo.toml` at `folder`) depends on by path,
/// in `[dependencies]`, `[dev-dependencies]`, `[build-dependencies]` and each of those under `[target.<cfg>]`.
///
/// A dependency's `path` is taken from `folder`. One with `workspace = true` takes its `path` from
/// `[workspace.dependencies]` of the nearest `Cargo.toml` at or above `folder` that has a `[workspace]`, from that
/// workspace's folder; with no such entry, or no `path` in it, it is not local and is skipped, as is a registry or
/// git dependency. A path outside the repository, or one where git sees no `Cargo.toml`, is an error naming it, and
/// so is a `Cargo.toml` above `folder` that cannot be read while looking for the workspace.
pub(crate) fn path_dependencies(
    entries: &[CoverEntry],
    folder: &str,
    manifest: &DeTable<'_>,
) -> Result<Vec<String>, String> {
    let named = |name: &str, what: &str| format!("the path dependency `{name}` of {} {what}", manifest_path(folder));
    let mut workspace = None;
    let mut found = Vec::new();
    for (name, dep) in dependency_tables(manifest).into_iter().flat_map(|deps| deps.iter()) {
        let (name, Some(dep)) = (name.get_ref().as_ref(), dep.get_ref().as_table()) else {
            continue;
        };
        let local = if dep.get("workspace").and_then(|w| w.get_ref().as_bool()) == Some(true) {
            if workspace.is_none() {
                workspace = Some(nearest_workspace(entries, folder)?);
            }
            workspace.iter().flatten().find_map(|(root, ws)| Some((root.as_str(), workspace_path(ws, name)?)))
        } else {
            str_at(dep, "path").map(|path| (folder, path))
        };
        let Some((base, path)) = local else {
            continue;
        };
        let dep_folder = join_path(base, path)
            .ok_or_else(|| named(name, "is outside the repository: use a path cover, and name it in outside"))?;
        let dep_manifest = manifest_path(&dep_folder);
        if !entries.iter().any(|entry| entry.path == dep_manifest) {
            let fix = "name the paths in covers, or add them with also";
            return Err(named(name, &format!("has no {dep_manifest} git sees: {fix}")));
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

/// The folder and manifest of the nearest `Cargo.toml` at or above `folder` with a `[workspace]` table.
fn nearest_workspace<'a>(entries: &'a [CoverEntry], folder: &str) -> Result<Option<(String, DeTable<'a>)>, String> {
    let mut folder = folder;
    loop {
        if let Some(manifest) = read_manifest(entries, folder)? {
            if manifest.get("workspace").is_some_and(|w| w.get_ref().is_table()) {
                return Ok(Some((folder.to_owned(), manifest)));
            }
        }
        if folder.is_empty() {
            return Ok(None);
        }
        folder = folder.rsplit_once('/').map_or("", |(parent, _)| parent);
    }
}

fn workspace_path<'w>(workspace: &'w DeTable<'_>, name: &str) -> Option<&'w str> {
    let members = workspace.get("workspace")?.get_ref().get("dependencies")?.get_ref();
    str_at(members.get(name)?.get_ref().as_table()?, "path")
}

fn str_at<'t>(table: &'t DeTable<'_>, key: &str) -> Option<&'t str> {
    table.get(key)?.get_ref().as_str()
}

fn manifest_path(folder: &str) -> String {
    if folder.is_empty() { "Cargo.toml".to_owned() } else { format!("{folder}/Cargo.toml") }
}
