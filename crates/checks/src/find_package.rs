//! `find_package`: the folder of the cargo package that holds a check's tests.

use toml::de::DeTable;

use crate::manifest_folders::manifest_folders;
use crate::manifest_path::manifest_path;
use crate::parent_folder::parent_folder;
use crate::read_manifest::read_manifest;
use crate::{Check, Cover, RepoReader};

const FIX: &str = "name the paths in covers, or add them with also";

/// The repository-relative folder (`.` is the top) of the package that holds `check`'s tests.
///
/// With `package` named in the cover: the one folder whose `Cargo.toml` has that `[package] name`, among every
/// `Cargo.toml` git sees. Exactly one readable match is used even when others cannot be read: repositories keep
/// deliberately broken manifests as fixtures, and an unreadable one is not checked for the name. When none names
/// it, the error names every one that could not be read, as the likely cause. Otherwise: the nearest folder at or
/// above the folder of `check.file` whose `Cargo.toml` has a `[package]` table; an unreadable `Cargo.toml` on the
/// way up is an error. No such package, or a name found in two folders, is an error naming the fix.
pub(crate) fn find_package(reader: &dyn RepoReader, check: &Check) -> Result<String, String> {
    match &check.cover {
        Cover::Package(Some(name)) => named_package(reader, name),
        _ => nearest_package(reader, &check.file),
    }
}

fn named_package(reader: &dyn RepoReader, name: &str) -> Result<String, String> {
    let mut found = Vec::new();
    let mut unreadable = Vec::new();
    for folder in manifest_folders(reader)? {
        match read_manifest(reader, &folder, |manifest| package_name(manifest) == Some(name)) {
            Ok(Some(true)) => found.push(folder),
            Ok(_) => {}
            // read_manifest's error ends with the same fix; it is said once, at the end of this one.
            Err(why) => unreadable.push(why.strip_suffix(&format!(": {FIX}")).unwrap_or(&why).to_owned()),
        }
    }
    match (found.as_slice(), unreadable.is_empty()) {
        ([only], _) => Ok(only.clone()),
        ([first, second, ..], _) => Err(format!(
            "the package `{name}` is in both {} and {}: {FIX}",
            manifest_path(first),
            manifest_path(second)
        )),
        ([], true) => Err(format!("no Cargo.toml git sees has a package named `{name}`: {FIX}")),
        ([], false) => Err(format!(
            "no readable Cargo.toml names the package `{name}`, and {}: fix them, or {FIX}",
            unreadable.join("; ")
        )),
    }
}

fn nearest_package(reader: &dyn RepoReader, check_file: &str) -> Result<String, String> {
    let mut folder = parent_folder(check_file);
    loop {
        let has_package = |manifest: &DeTable<'_>| manifest.get("package").is_some_and(|p| p.get_ref().is_table());
        if read_manifest(reader, folder, has_package)? == Some(true) {
            return Ok(folder.to_owned());
        }
        if folder == "." {
            return Err(format!(
                "no Cargo.toml with a [package] at or above {check_file}: name the package with `package`, or use a path cover"
            ));
        }
        folder = parent_folder(folder);
    }
}

fn package_name<'a>(manifest: &'a DeTable<'_>) -> Option<&'a str> {
    manifest.get("package")?.get_ref().get("name")?.get_ref().as_str()
}
