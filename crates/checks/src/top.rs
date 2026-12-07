//! `Top`: what the top `Cargo.toml` says about its packages, and `Top::from_manifest`, its one constructor; they
//! live together.

use toml::de::DeTable;

/// What the top `Cargo.toml` says about its packages: whether it has a `[package]` table, and its workspace's
/// `members` and `exclude`.
pub(crate) struct Top {
    pub(crate) package: bool,
    pub(crate) members: Vec<String>,
    pub(crate) exclude: Vec<String>,
}

impl Top {
    /// The `Top` of a parsed top `Cargo.toml`: `package` is whether its `package` key is a table, and `members` and
    /// `exclude` are the string items of `workspace.members` and `workspace.exclude`, other items skipped; a missing
    /// workspace or list is empty.
    pub(crate) fn from_manifest(manifest: &DeTable<'_>) -> Top {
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
}

#[cfg(test)]
#[path = "top_tests.rs"]
mod top_tests;
