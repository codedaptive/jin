//! `built_packages`: the folders of the packages a cargo check's run builds.

use std::collections::BTreeSet;

use crate::find_package::find_package;
use crate::glob_matches::glob_matches;
use crate::manifest_path::manifest_path;
use crate::manifest_from_run::manifest_from_run;
use crate::package_name::package_name;
use crate::path_closure::path_closure;
use crate::read_manifest::read_manifest;
use crate::run_options::run_options;
use crate::tracked_manifest::tracked_manifest;
use crate::{Check, Cover, CoverError, RepoReader};

/// The repository-relative folders of the packages `check`'s run builds, read from its `run_options`.
///
/// First, in every case, a `--manifest-path` is resolved by `manifest_from_run` and read by `tracked_manifest`: one
/// git does not track is that function's unresolved error.
///
/// With `--workspace` or `--all` among the words, the run builds every one of `members` (the folders the caller
/// counts as the workspace's members) but those `--exclude` names: `--exclude X` or `--exclude=X`, repeated, each a
/// package name or a glob of one (`*` any run of characters, `?` one, as `glob_matches` reads them). A member is
/// excluded when its `[package] name` matches one; only then are the members' manifests read, and a member with no
/// `Cargo.toml` or no name is never excluded.
///
/// Otherwise, two or more different names given with `-p` or `--package` build each of them: each name's folder is the
/// one `find_package` gives for the check with that name as its cover's `package`, in name order. One name builds the
/// package `find_package` gives for the check with no cover `package`, read from the run: that name's folder, or the
/// `--manifest-path`'s when its package is that name. With no name the run builds the one package `find_package` gives
/// for the check. When the run gives `-p` names, each name's folder must
/// be in the `path_closure` of `selectable` (the folders cargo can select: the loaded package, or the workspace's
/// members), as cargo selects only those packages and their path dependencies (spec s8).
///
/// Unresolved, naming the check, where cargo refuses the command or the manifest is not in the repository: an option
/// of `run_options` with no value (`--exclude` among them), an error of `manifest_from_run` (a `--manifest-path`
/// outside the repository among them), `--exclude` without `--workspace` or `--all`, and a `-p` name whose folder is
/// not in that closure. The errors of `tracked_manifest`, of `find_package`, of `path_closure` and of `read_manifest`
/// reading a member's manifest are returned as they are.
pub(crate) fn built_packages(
    reader: &dyn RepoReader,
    check: &Check,
    members: &[String],
    selectable: &[String],
) -> Result<Vec<String>, CoverError> {
    let refused = |what: String| CoverError::unresolved(format!("check `{}`: {what}: fix the command", check.id));
    let options = run_options(&check.run).map_err(refused)?;
    if let Some(manifest) = manifest_from_run(check).map_err(refused)? {
        tracked_manifest(reader, check, &manifest, |_| ())?;
    }
    let values = |flags: &[&str]| -> Vec<&str> {
        options.iter().filter(|(flag, _)| flags.contains(flag)).filter_map(|(_, value)| *value).collect()
    };
    let excluded = values(&["--exclude"]);
    if !options.iter().any(|(word, _)| matches!(*word, "--workspace" | "--all")) {
        if !excluded.is_empty() {
            return Err(refused("--exclude can only be used together with --workspace".to_owned()));
        }
        return named_folders(reader, check, values(&["-p", "--package"]).into_iter().collect(), selectable);
    }
    let mut built = Vec::new();
    for folder in members {
        let name = if excluded.is_empty() {
            None
        } else {
            read_manifest(reader, folder, |manifest| package_name(manifest).map(str::to_owned))?.flatten()
        };
        if !name.is_some_and(|name| excluded.iter().any(|pattern| glob_matches(pattern, &name))) {
            built.push(folder.clone());
        }
    }
    Ok(built)
}

/// The folders of the packages `names` (the run's `-p` names) build, in name order, as `built_packages` says: with one
/// name, the one `find_package` reads from the run, the cover's `package` set aside; with no name, the one it gives for
/// the check. A name whose folder is not in the `path_closure` of `selectable` is unresolved.
fn named_folders(
    reader: &dyn RepoReader,
    check: &Check,
    names: BTreeSet<&str>,
    selectable: &[String],
) -> Result<Vec<String>, CoverError> {
    let named = |name: &str| Check { cover: Cover::Package(Some(name.to_owned())), ..check.clone() };
    let folders = match names.len() {
        0 => vec![find_package(reader, check)?],
        1 => vec![find_package(reader, &Check { cover: Cover::Package(None), ..check.clone() })?],
        _ => names.iter().map(|name| find_package(reader, &named(name))).collect::<Result<Vec<_>, _>>()?,
    };
    if names.is_empty() {
        return Ok(folders);
    }
    selected(reader, check, &names, folders, selectable)
}

/// `folders`, one per name of `names` in the same order, when each is in the `path_closure` of `selectable`.
fn selected(
    reader: &dyn RepoReader,
    check: &Check,
    names: &BTreeSet<&str>,
    folders: Vec<String>,
    selectable: &[String],
) -> Result<Vec<String>, CoverError> {
    let closure = path_closure(reader, selectable.to_vec(), true)?;
    match names.iter().zip(&folders).find(|(_, folder)| !closure.contains(*folder)) {
        Some((name, folder)) => Err(CoverError::unresolved(format!(
            "check `{}`: -p {name} names {}, which cargo cannot select: it is not the loaded package, a member of its \
             workspace or a path dependency of one: fix the command",
            check.id,
            manifest_path(folder)
        ))),
        None => Ok(folders),
    }
}

#[cfg(test)]
#[path = "built_packages_tests.rs"]
mod built_packages_tests;
