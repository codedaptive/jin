//! `has_package`: whether a `Cargo.toml` has a `[package]` table.

use toml::de::DeTable;

/// True when `manifest` has a `package` key holding a table; a `package` that is not a table is not a package.
pub(crate) fn has_package(manifest: &DeTable<'_>) -> bool {
    manifest.get("package").is_some_and(|p| p.get_ref().is_table())
}

#[cfg(test)]
#[path = "has_package_tests.rs"]
mod has_package_tests;
