//! `find_package`: the folder of the cargo package that holds a check's tests.

use checks::{Check, Cover};
use receipts::CoverEntry;
use toml::de::DeTable;

use super::read_manifest::read_manifest;

/// The repository-relative folder (`""` is the top) of the package that holds `check`'s tests.
///
/// With `package` named in the cover: the one folder whose `Cargo.toml` has that `[package] name`, among every
/// `Cargo.toml` git sees. A readable one that names it is used even when others cannot be read: cargo requires
/// package names to be unique, and repositories keep deliberately broken manifests as fixtures. When none names
/// it, the error names every one that could not be read, as the likely cause. Otherwise: the nearest folder at or
/// above the folder of `check.file` whose `Cargo.toml` has a `[package]` table; an unreadable `Cargo.toml` on the
/// way up is an error. No such package, or a name found in two folders, is an error naming the fix.
pub(crate) fn find_package(entries: &[CoverEntry], check: &Check) -> Result<String, String> {
    match &check.cover {
        Cover::Package(Some(name)) => named_package(entries, name),
        _ => nearest_package(entries, &check.file),
    }
}

fn named_package(entries: &[CoverEntry], name: &str) -> Result<String, String> {
    let fix = "name the paths in covers, or add them with also";
    let mut found = Vec::new();
    let mut unreadable = Vec::new();
    let manifests = entries.iter().filter_map(|entry| Some((entry.path.as_str(), manifest_folder(&entry.path)?)));
    for (path, folder) in manifests {
        match read_manifest(entries, folder) {
            Ok(manifest) if manifest.as_ref().and_then(package_name) == Some(name) => found.push(path),
            Ok(_) => {}
            // read_manifest's error ends with the same fix; it is said once, at the end of this one.
            Err(why) => unreadable.push(why.strip_suffix(&format!(": {fix}")).unwrap_or(&why).to_owned()),
        }
    }
    match (found.as_slice(), unreadable.is_empty()) {
        ([only], _) => Ok(manifest_folder(only).unwrap_or_default().to_owned()),
        ([first, second, ..], _) => Err(format!("the package `{name}` is in both {first} and {second}: {fix}")),
        ([], true) => Err(format!("no Cargo.toml git sees has a package named `{name}`: {fix}")),
        ([], false) => Err(format!(
            "no readable Cargo.toml names the package `{name}`, and {}: fix them, or {fix}",
            unreadable.join("; ")
        )),
    }
}

fn nearest_package(entries: &[CoverEntry], check_file: &str) -> Result<String, String> {
    let mut folder = parent(check_file);
    loop {
        let manifest = read_manifest(entries, folder)?;
        if manifest.is_some_and(|manifest| manifest.get("package").is_some_and(|p| p.get_ref().is_table())) {
            return Ok(folder.to_owned());
        }
        if folder.is_empty() {
            return Err(format!(
                "no Cargo.toml with a [package] at or above {check_file}: name the package with `package`, or use a path cover"
            ));
        }
        folder = parent(folder);
    }
}

/// The folder of a `Cargo.toml` entry's path; `None` for any other path.
fn manifest_folder(path: &str) -> Option<&str> {
    match path.strip_suffix("Cargo.toml")? {
        "" => Some(""),
        folder => folder.strip_suffix('/'),
    }
}

fn package_name<'a>(manifest: &'a DeTable<'_>) -> Option<&'a str> {
    manifest.get("package")?.get_ref().get("name")?.get_ref().as_str()
}

fn parent(path: &str) -> &str {
    path.rsplit_once('/').map_or("", |(parent, _)| parent)
}
