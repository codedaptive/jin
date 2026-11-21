//! `find_package`: the folder of the cargo package that holds a check's tests.

use toml::de::DeTable;

use crate::manifest_folders::manifest_folders;
use crate::manifest_path::manifest_path;
use crate::parent_folder::parent_folder;
use crate::read_manifest::read_manifest;
use crate::{Check, Cover, CoverError, RepoReader};

const FIX: &str = "name the paths in covers, or add them with also";

/// The repository-relative folder (`.` is the top) of the package that holds `check`'s tests.
///
/// With `package` named in the cover: the one folder whose `Cargo.toml` has that `[package] name`, among every
/// `Cargo.toml` git sees. Exactly one match is used even when other manifests are unresolved (a link or submodule,
/// not UTF-8, not valid TOML): repositories keep deliberately broken manifests as fixtures, and such a one is not
/// checked for the name. When none names it, the error names every unresolved one, as the likely cause. A read
/// failure (the reader could not list a folder or read a `Cargo.toml`) is returned at once: the file git could not
/// read may hold the same name, so whether the name is unique cannot be known. Otherwise: the nearest folder at or
/// above the folder of `check.file` whose `Cargo.toml` has a `[package]` table; any error reading a `Cargo.toml`
/// on the way up is returned as it is. No such package, or a name found in two folders, is unresolved, naming the
/// fix.
pub(crate) fn find_package(reader: &dyn RepoReader, check: &Check) -> Result<String, CoverError> {
    match &check.cover {
        Cover::Package(Some(name)) => named_package(reader, name),
        _ => nearest_package(reader, &check.file),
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
    let message = match (found.as_slice(), unreadable.is_empty()) {
        ([only], _) => return Ok(only.clone()),
        ([first, second, ..], _) => format!(
            "the package `{name}` is in both {} and {}: {FIX}",
            manifest_path(first),
            manifest_path(second)
        ),
        ([], true) => format!("no Cargo.toml git sees has a package named `{name}`: {FIX}"),
        ([], false) => format!(
            "no readable Cargo.toml names the package `{name}`, and {}: fix them, or {FIX}",
            unreadable.join("; ")
        ),
    };
    Err(CoverError::unresolved(message))
}

fn nearest_package(reader: &dyn RepoReader, check_file: &str) -> Result<String, CoverError> {
    let mut folder = parent_folder(check_file);
    loop {
        let has_package = |manifest: &DeTable<'_>| manifest.get("package").is_some_and(|p| p.get_ref().is_table());
        if read_manifest(reader, folder, has_package)? == Some(true) {
            return Ok(folder.to_owned());
        }
        if folder == "." {
            return Err(CoverError::unresolved(format!(
                "no Cargo.toml with a [package] at or above {check_file}: name the package with `package`, or use a path cover"
            )));
        }
        folder = parent_folder(folder);
    }
}

fn package_name<'a>(manifest: &'a DeTable<'_>) -> Option<&'a str> {
    manifest.get("package")?.get_ref().get("name")?.get_ref().as_str()
}
