//! `read_cargo_package`: one workspace member's package and the kinds of test target it has.

use toml::de::DeTable;

use crate::cargo_package::CargoPackage;
use crate::folder_file::folder_file;
use crate::manifest_file::MANIFEST_FILE;
use crate::manifest_path::manifest_path;
use crate::proposal_text::{PROPOSAL_FIX, PROPOSAL_READER};
use crate::read_toml_file::read_toml_file;
use crate::{CoverError, EntryKind, FolderEntry, RepoReader};

/// What a package's `Cargo.toml` declares: its `[package] name` when that is a string, a `[lib]` table, and
/// non-empty `[[bin]]` and `[[test]]` arrays.
struct Declared {
    name: Option<String>,
    lib: bool,
    bins: bool,
    tests: bool,
}

/// The package in the repository-relative `folder` (`.` is the top), read from its `Cargo.toml` and its folders.
///
/// Its targets are what the manifest declares, else what cargo finds by itself: a library when there is a `[lib]`
/// table or a file `src/lib.rs`; binaries when there are `[[bin]]` entries, a file `src/main.rs`, or a `src/bin/`
/// holding a file `*.rs` or a folder that holds a file `main.rs`; integration tests when there are `[[test]]` entries,
/// or a `tests/` holding a file `*.rs` or a folder that holds a file `main.rs`.
///
/// No `Cargo.toml` in `folder`, a manifest without a string `[package] name`, or a name that is empty or not only
/// ASCII letters, digits, `-` and `_` (Cargo's package-name rule) is unresolved, as is a manifest `read_toml_file`
/// cannot read. The reader failing to list a folder or read the manifest is a read failure.
pub(crate) fn read_cargo_package(reader: &dyn RepoReader, folder: &str) -> Result<CargoPackage, CoverError> {
    let Some(declared) = read_toml_file(reader, folder, MANIFEST_FILE, PROPOSAL_READER, PROPOSAL_FIX, declared)? else {
        return Err(CoverError::unresolved(format!(
            "the workspace member `{folder}` has no Cargo.toml: fix the members list, or write jin.toml by hand"
        )));
    };
    let path = manifest_path(folder);
    let Some(name) = declared.name else {
        return Err(CoverError::unresolved(format!("{path} has no [package] name: {PROPOSAL_FIX}")));
    };
    if name.is_empty() || !name.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_')) {
        return Err(CoverError::unresolved(format!(
            "{path} names the package `{name}`, which is not ASCII letters, digits, `-` and `_` (Cargo's package-name \
             rule): {PROPOSAL_FIX}"
        )));
    }
    let top = reader.list_folder(folder).map_err(CoverError::read_failure)?;
    let src = listing_of(reader, &top, folder, "src")?;
    let src_folder = folder_file(folder, "src");
    let has_file = |listing: &[FolderEntry], name: &str| {
        listing.iter().any(|entry| entry.kind == EntryKind::File && entry.name == name)
    };
    Ok(CargoPackage {
        lib: declared.lib || has_file(&src, "lib.rs"),
        bins: declared.bins
            || has_file(&src, "main.rs")
            || has_targets(reader, &listing_of(reader, &src, &src_folder, "bin")?, &folder_file(&src_folder, "bin"))?,
        integration: declared.tests
            || has_targets(reader, &listing_of(reader, &top, folder, "tests")?, &folder_file(folder, "tests"))?,
        name,
        folder: folder.to_owned(),
    })
}

fn declared(manifest: &DeTable<'_>) -> Declared {
    let section = |key: &str| manifest.get(key).map(|value| value.get_ref());
    let has_entries = |key: &str| section(key).and_then(|value| value.as_array()).is_some_and(|items| !items.is_empty());
    Declared {
        name: section("package")
            .and_then(|package| package.get("name"))
            .and_then(|name| name.get_ref().as_str())
            .map(str::to_owned),
        lib: section("lib").is_some_and(|lib| lib.is_table()),
        bins: has_entries("bin"),
        tests: has_entries("test"),
    }
}

/// The listing of the folder `name` in the repository-relative `folder`, whose listing is `parent`; empty when
/// `parent` has no folder `name`, so a folder that is not there is never listed.
fn listing_of(
    reader: &dyn RepoReader,
    parent: &[FolderEntry],
    folder: &str,
    name: &str,
) -> Result<Vec<FolderEntry>, CoverError> {
    if !parent.iter().any(|entry| entry.kind == EntryKind::Folder && entry.name == name) {
        return Ok(Vec::new());
    }
    reader.list_folder(&folder_file(folder, name)).map_err(CoverError::read_failure)
}

/// Whether the folder at `path`, whose listing is `listing`, holds a target cargo finds by itself: a file `*.rs`, or
/// a folder that holds a file `main.rs`.
fn has_targets(reader: &dyn RepoReader, listing: &[FolderEntry], path: &str) -> Result<bool, CoverError> {
    if listing.iter().any(|entry| entry.kind == EntryKind::File && entry.name.ends_with(".rs")) {
        return Ok(true);
    }
    for entry in listing.iter().filter(|entry| entry.kind == EntryKind::Folder) {
        let inner = reader.list_folder(&folder_file(path, &entry.name)).map_err(CoverError::read_failure)?;
        if inner.iter().any(|file| file.kind == EntryKind::File && file.name == "main.rs") {
            return Ok(true);
        }
    }
    Ok(false)
}

#[cfg(test)]
#[path = "read_cargo_package_tests.rs"]
mod read_cargo_package_tests;
