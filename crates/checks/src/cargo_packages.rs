//! `cargo_packages`: the Cargo packages the top `Cargo.toml` of a repository names.

use toml::de::DeTable;

use crate::cargo_package::CargoPackage;
use crate::member_folders::member_folders;
use crate::proposal_text::{PROPOSAL_FIX, PROPOSAL_READER};
use crate::read_cargo_package::read_cargo_package;
use crate::read_toml_file::read_toml_file;
use crate::{CoverError, RepoReader};

/// What the top `Cargo.toml` says about its packages: whether it has a `[package]` table, and its workspace's
/// `members` and `exclude`.
struct Top {
    package: bool,
    members: Vec<String>,
    exclude: Vec<String>,
}

/// The packages of the repository's top `Cargo.toml`, sorted by name; `None` when the top has no `Cargo.toml`.
///
/// They are the top's own package when it has a `[package]` table, and the folders its `workspace.members` name minus
/// `workspace.exclude` (`member_folders`). Each package folder is read once by `read_cargo_package`; the top
/// `Cargo.toml` is also read first here, for its `[package]` and workspace tables. Only the string items of
/// `members` and `exclude` are used, and a missing list is empty. No other `Cargo.toml` is read: repositories keep
/// deliberately broken manifests as fixtures. A top `Cargo.toml` that cannot be read as TOML is unresolved, naming it;
/// the errors of `member_folders` and `read_cargo_package` are returned as they are.
pub(crate) fn cargo_packages(reader: &dyn RepoReader) -> Result<Option<Vec<CargoPackage>>, CoverError> {
    let Some(top) = read_toml_file(reader, ".", "Cargo.toml", PROPOSAL_READER, PROPOSAL_FIX, top)? else {
        return Ok(None);
    };
    let mut folders = member_folders(reader, &top.members, &top.exclude)?;
    if top.package && !folders.iter().any(|folder| folder == ".") {
        folders.push(".".to_owned());
    }
    let mut packages =
        folders.iter().map(|folder| read_cargo_package(reader, folder)).collect::<Result<Vec<_>, _>>()?;
    packages.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(Some(packages))
}

fn top(manifest: &DeTable<'_>) -> Top {
    let workspace = manifest.get("workspace").map(|workspace| workspace.get_ref());
    let strings = |key: &str| -> Vec<String> {
        let items = workspace.and_then(|workspace| workspace.get(key)).and_then(|list| list.get_ref().as_array());
        items.into_iter().flatten().filter_map(|item| item.get_ref().as_str()).map(str::to_owned).collect()
    };
    Top {
        package: manifest.get("package").is_some_and(|package| package.get_ref().is_table()),
        members: strings("members"),
        exclude: strings("exclude"),
    }
}
