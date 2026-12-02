//! `built_packages`: the folders of the packages a cargo check's run builds.

use std::collections::BTreeSet;

use crate::find_package::find_package;
use crate::glob_matches::glob_matches;
use crate::manifest_from_run::manifest_from_run;
use crate::package_name::package_name;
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
/// one `find_package` gives for the check with that name as its cover's `package`, in name order. Otherwise the run
/// builds the one package `find_package` gives for the check.
///
/// `CoverError::no_package`, naming the check, where cargo refuses the command or the manifest is not in the
/// repository: an option of `run_options` with no value (`--exclude` among them), an error of `manifest_from_run`
/// (a `--manifest-path` outside the repository among them), and `--exclude` without `--workspace` or `--all`. The
/// errors of `tracked_manifest`, of `find_package` and of `read_manifest` reading a member's manifest are returned as
/// they are.
pub(crate) fn built_packages(
    reader: &dyn RepoReader,
    check: &Check,
    members: &[String],
) -> Result<Vec<String>, CoverError> {
    let refused = |what: String| CoverError::no_package(format!("check `{}`: {what}: fix the command", check.id));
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
        let names: BTreeSet<&str> = values(&["-p", "--package"]).into_iter().collect();
        if names.len() < 2 {
            return find_package(reader, check).map(|folder| vec![folder]);
        }
        let named = |name: &str| Check { cover: Cover::Package(Some(name.to_owned())), ..check.clone() };
        return names.into_iter().map(|name| find_package(reader, &named(name))).collect();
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
