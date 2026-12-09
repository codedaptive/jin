//! `outside_members`: the manifests cargo reads to find its way when it builds what a check's run builds.

use std::collections::BTreeSet;

use toml::de::DeTable;

use crate::built_packages::built_packages;
use crate::folder_file::folder_file;
use crate::manifest_from_run::manifest_from_run;
use crate::manifest_path::manifest_path;
use crate::member_folders::member_folders;
use crate::nearest_package::nearest_package;
use crate::nearest_workspace::nearest_workspace;
use crate::neither_table::neither_table;
use crate::parent_folder::parent_folder;
use crate::path_closure::path_closure;
use crate::read_manifest::read_manifest;
use crate::resolve_path::resolve_path;
use crate::top::Top;
use crate::tracked_manifest::tracked_manifest;
use crate::{Check, CoverError, RepoReader};

/// The `Cargo.toml` paths, sorted and unique, of the workspace members that none of the packages `check`'s run builds
/// is or depends on, and of the packages those members depend on by path, followed through (spec s8, the learning
/// run): the manifests cargo reads to find its way through the workspace when it builds those packages, beside
/// their own.
///
/// The workspace is the one cargo loads, alone: the `nearest_workspace` (the folder itself first) of the folder of the
/// `--manifest-path` when the run gives one, else of the check file's folder, where the run happens (spec s4). So a
/// check in a nested workspace, or a manifest in one, reads that workspace's members and not the top's. Its
/// `workspace.members` and `workspace.exclude` are read from its folder, the root, and its own `Cargo.toml` is never
/// listed: it holds the workspace, so it is an input of every member's build.
///
/// Empty when the check's runner is not cargo (the notion is cargo's), when no workspace holds that folder (as when the
/// repository has no top `Cargo.toml`, or a top with no `[workspace]`) and cargo accepts the run, when the root names
/// no members (`member_folders`) and `built_packages` accepts the run, or when, with a workspace, `built_packages`
/// fails with `CoverError::no_package`: the run builds every member of a virtual workspace (no `[package]` at or above
/// the check file, or a `--manifest-path` naming a manifest with `[workspace]` and no `[package]`). With or without a
/// workspace, a command cargo refuses (`manifest_from_run`'s errors, a manifest outside the repository among them, an
/// option with no value, `--exclude` without `--workspace` or `--all`), a package name in no folder or in two, and a
/// `--manifest-path` naming a manifest with neither a `[package]` nor a `[workspace]` table are unresolved errors: what
/// the run builds cannot be worked out, so `built_packages` reads the run even when no workspace holds the folder. So
/// is a `-p` name whose folder is not in the `path_closure` of what cargo can select: the members with a workspace,
/// else the loaded package alone. With no workspace the loaded package is the `--manifest-path`'s folder, else
/// `nearest_package`'s; with no `[package]` at or above the check file, its error comes after `manifest_from_run`'s and
/// before `built_packages`'s: cargo finds no package manifest. When a package is loaded, a `-p` name in no folder or in
/// two keeps `find_package`'s error. With a workspace, the members are those folders, and the root when its
/// `Cargo.toml` has a `[package]`, as cargo counts it, added here even when the root names no members;
/// `built_packages` gives the packages the run builds (every member but those `--exclude` names for `--workspace` or
/// `--all`, so that with no `--exclude` nothing is listed). Their `path_closure` is taken, and the members whose
/// folders are not in it (by exact folder: a package at the root does not take the members under it) are walked with
/// `path_closure`; every folder that walk reaches is listed unless it is taken or is the root.
///
/// In both walks a path dependency outside the repository is passed over, neither followed nor listed: spec s8 does not
/// report a path outside the repository (`package_folders`, for the package cover, keeps it an error). The errors of
/// `tracked_manifest` (a `--manifest-path` git does not track), of `nearest_workspace` and of `read_manifest` reading
/// the root's `Cargo.toml` (the package cover's wording), of `member_folders`, the other errors of `built_packages` (a
/// read failure, a `Cargo.toml` that cannot be read as TOML), and the other errors of both walks (a path dependency
/// with no `Cargo.toml` git sees, a manifest that cannot be read or parsed, a read failure) are returned as they are:
/// jin refuses to give a list it could not work out.
pub fn outside_members(check: &Check, reader: &dyn RepoReader) -> Result<Vec<String>, CoverError> {
    if check.runner.as_deref() != Some("cargo") {
        return Ok(Vec::new());
    }
    let Some(root) = workspace_root(reader, check)? else {
        // No workspace, so nothing is outside; the run is still read, for the errors of a run cargo refuses. With no
        // `--manifest-path`, cargo loads the manifest at or above the check file's folder, whatever the run names.
        let loaded = match manifest_from_run(check).ok().flatten() {
            Some(manifest) => parent_folder(&manifest).to_owned(),
            None => nearest_package(reader, &check.file)?,
        };
        built_packages(reader, check, &[], &[loaded])?;
        return Ok(Vec::new());
    };
    let Some(top) = read_manifest(reader, &root, Top::from_manifest)? else {
        return Ok(Vec::new());
    };
    let mut members = member_folders(reader, &in_root(&root, &top.members), &in_root(&root, &top.exclude))?;
    let listed = !members.is_empty();
    // cargo counts the workspace's own package as a member, listed or not.
    if top.package && !members.contains(&root) {
        members.push(root.clone());
    }
    let built = match built_packages(reader, check, &members, &members) {
        Ok(folders) => folders,
        Err(why) if why.is_no_package() => return Ok(Vec::new()),
        Err(why) => return Err(why),
    };
    if !listed {
        return Ok(Vec::new());
    }
    let taken = path_closure(reader, built, true)?;
    let outside = members.into_iter().filter(|folder| *folder != root && !taken.contains(folder)).collect();
    let reached = path_closure(reader, outside, true)?;
    // A BTreeSet of the paths, not of the folders: `a-b/Cargo.toml` sorts before `a/Cargo.toml`, `a` before `a-b`.
    Ok(reached
        .difference(&taken)
        .filter(|folder| **folder != root)
        .map(|folder| manifest_path(folder))
        .collect::<BTreeSet<String>>()
        .into_iter()
        .collect())
}

/// The folder of the workspace cargo loads for `check`'s run: the `nearest_workspace` of the manifest's folder with a
/// `--manifest-path`, read only when git tracks it (`tracked_manifest`); else that of the check file's folder, where
/// the run happens (spec s4). `None` when no workspace holds the folder, so no member is outside. Unresolved when
/// `manifest_from_run` refuses the command, or the manifest has neither a `[package]` nor a `[workspace]` table, which
/// cargo refuses whether or not a workspace lies above it.
fn workspace_root(reader: &dyn RepoReader, check: &Check) -> Result<Option<String>, CoverError> {
    let manifest = manifest_from_run(check)
        .map_err(|what| CoverError::unresolved(format!("check `{}`: {what}: fix the command", check.id)))?;
    let folder = match &manifest {
        Some(manifest) => {
            if !tracked_manifest(reader, check, manifest, cargo_reads)? {
                return Err(neither_table(check, manifest));
            }
            parent_folder(manifest)
        }
        None => parent_folder(&check.file),
    };
    Ok(nearest_workspace(reader, folder)?.map(|(root, _)| root))
}

/// Whether cargo takes `manifest` as one: it has a `[package]` or a `[workspace]` table.
fn cargo_reads(manifest: &DeTable<'_>) -> bool {
    ["package", "workspace"].into_iter().any(|key| manifest.get(key).is_some_and(|table| table.get_ref().is_table()))
}

/// `entries` of the workspace at `root` (`workspace.members` or `workspace.exclude`) as repository-relative paths.
/// At the top they are as written; elsewhere each is read from `root`, and one that leaves the repository is joined
/// to `root` as written, so that `member_folders` refuses its `..`.
fn in_root(root: &str, entries: &[String]) -> Vec<String> {
    entries
        .iter()
        .map(|entry| match root {
            "." => entry.clone(),
            _ => resolve_path(root, entry, false, 0).unwrap_or_else(|_| folder_file(root, entry)),
        })
        .collect()
}

#[cfg(test)]
#[path = "outside_members_split.rs"]
mod outside_members_split;
#[cfg(test)]
#[path = "outside_members_tests.rs"]
mod outside_members_tests;
