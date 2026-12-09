//! `package_name`: the `[package] name` of a parsed `Cargo.toml`.

use toml::de::DeTable;

/// The manifest's `[package] name` when it is a string; `None` when the manifest has no `[package]` table or no
/// string `name` in it.
pub(crate) fn package_name<'a>(manifest: &'a DeTable<'_>) -> Option<&'a str> {
    manifest.get("package")?.get_ref().get("name")?.get_ref().as_str()
}

#[cfg(test)]
#[path = "package_name_tests.rs"]
mod package_name_tests;
