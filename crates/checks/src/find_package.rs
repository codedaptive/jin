//! `find_package`: the folder of the cargo package that holds a check's tests.

use toml::de::DeTable;

use crate::manifest_folders::manifest_folders;
use crate::manifest_from_run::manifest_from_run;
use crate::manifest_path::manifest_path;
use crate::package_from_run::package_from_run;
use crate::package_in_run::PackageInRun;
use crate::package_name::package_name;
use crate::parent_folder::parent_folder;
use crate::read_manifest::read_manifest;
use crate::tracked_manifest::tracked_manifest;
use crate::{Check, Cover, CoverError, RepoReader};

const FIX: &str = "name the paths in covers, or add them with also";

/// The repository-relative folder (`.` is the top) of the package that holds `check`'s tests, found in this order:
/// the cover's `package`, then the package the run command names (`package_from_run`), then the nearest package at
/// or above the folder of `check.file`. With the cover's `package`, the run command is read only for its
/// `--manifest-path` (`manifest_from_run`), and that manifest is read with `tracked_manifest`: an untracked one gives
/// `tracked_manifest`'s error, and a tracked one that cannot be read or parsed gives the read's error. Any other fault
/// in the command, a manifest `manifest_from_run` refuses among them, is not looked at.
///
/// A name, from `package` or `-p`: the one folder whose `Cargo.toml` has that `[package] name`, among every
/// `Cargo.toml` git sees. Exactly one match is used even when other manifests are unresolved (a link or submodule,
/// not UTF-8, not valid TOML): repositories keep deliberately broken manifests as fixtures, and such a one is not
/// checked for the name. When none names it, the error names every unresolved one, as the likely cause. A read
/// failure (the reader could not list a folder or read a `Cargo.toml`) is returned at once: the file git could not
/// read may hold the same name, so whether the name is unique cannot be known. A name in no folder or in two is
/// unresolved, naming the fix, and also names every unresolved manifest when there is one.
///
/// A manifest, from `--manifest-path`: a manifest git does not track is `tracked_manifest`'s unresolved error, naming
/// the path and saying to track the manifest, whether a name is given too, in the command or the cover. Alone, it
/// gives its folder when it has a `[package]` table; one with no `[package]` (a virtual workspace) is unresolved.
/// When the command gives both, a manifest whose package is the one named wins; otherwise the name is looked up
/// across the repository, so a name in one folder is that folder, and a name in two folders is unresolved rather
/// than guessed (cargo would pick the one in the manifest's workspace).
///
/// Nearest: the first folder, going up, whose `Cargo.toml` has a `[package]` table; none is unresolved, naming the
/// fix. Errors from `package_from_run`, and any error reading a `Cargo.toml` of the manifest or on the way up, are
/// returned as they are.
///
/// Of its own errors, those that find no package are `CoverError::no_package`: a name in no folder or in two while
/// every `Cargo.toml` could be read as TOML, a manifest with no `[package]`, and none at or above the check file. A
/// name in no folder or in two while some `Cargo.toml` could not be read as TOML, and a manifest git does not track,
/// are plain unresolved: the manifest that decides the answer is one jin could not read.
pub(crate) fn find_package(reader: &dyn RepoReader, check: &Check) -> Result<String, CoverError> {
    if let Cover::Package(Some(name)) = &check.cover {
        if let Ok(Some(manifest)) = manifest_from_run(check) {
            tracked_manifest(reader, check, &manifest, |_| ())?;
        }
        return named_package(reader, name);
    }
    match package_from_run(check)? {
        Some(PackageInRun { name: Some(name), manifest: Some(manifest) }) => {
            if tracked_manifest(reader, check, &manifest, |table| package_name(table) == Some(name.as_str()))? {
                return Ok(parent_folder(&manifest).to_owned());
            }
            named_package(reader, &name)
        }
        Some(PackageInRun { name: Some(name), manifest: None }) => named_package(reader, &name),
        Some(PackageInRun { name: None, manifest: Some(manifest) }) => manifest_package(reader, check, &manifest),
        Some(PackageInRun { name: None, manifest: None }) | None => nearest_package(reader, &check.file),
    }
}

fn named_package(reader: &dyn RepoReader, name: &str) -> Result<String, CoverError> {
    let mut found = Vec::new();
    let mut unreadable = Vec::new();
    for folder in manifest_folders(reader).map_err(CoverError::read_failure)? {
        match read_manifest(reader, &folder, |manifest| package_name(manifest) == Some(name)) {
            Ok(Some(true)) => found.push(folder),
            Ok(_) => {}
            Err(why) if why.is_read_failure() => return Err(why),
            // read_manifest's error ends with the same fix; it is said once, at the end of this one.
            Err(why) => {
                let why = why.to_string();
                unreadable.push(why.strip_suffix(&format!(": {FIX}")).unwrap_or(&why).to_owned());
            }
        }
    }
    let unread = unreadable.join("; ");
    Err(match (found.as_slice(), unreadable.is_empty()) {
        ([only], _) => return Ok(only.clone()),
        ([first, second, ..], true) => CoverError::no_package(format!(
            "the package `{name}` is in both {} and {}: {FIX}",
            manifest_path(first),
            manifest_path(second)
        )),
        ([first, second, ..], false) => CoverError::unresolved(format!(
            "the package `{name}` is in both {} and {}, and {unread}: fix them, or {FIX}",
            manifest_path(first),
            manifest_path(second)
        )),
        ([], true) => CoverError::no_package(format!("no Cargo.toml git sees has a package named `{name}`: {FIX}")),
        ([], false) => CoverError::unresolved(format!(
            "no readable Cargo.toml names the package `{name}`, and {unread}: fix them, or {FIX}"
        )),
    })
}

fn manifest_package(reader: &dyn RepoReader, check: &Check, manifest: &str) -> Result<String, CoverError> {
    if tracked_manifest(reader, check, manifest, has_package)? {
        return Ok(parent_folder(manifest).to_owned());
    }
    Err(CoverError::no_package(format!(
        "check `{}`: {manifest} has no [package], so the run names no one package: name it with -p or `package`",
        check.id
    )))
}

fn nearest_package(reader: &dyn RepoReader, check_file: &str) -> Result<String, CoverError> {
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

fn has_package(manifest: &DeTable<'_>) -> bool {
    manifest.get("package").is_some_and(|p| p.get_ref().is_table())
}
