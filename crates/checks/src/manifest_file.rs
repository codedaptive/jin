//! The file name of a Cargo package's manifest.

/// The name of the manifest file at the top of every Cargo package and workspace folder.
pub const MANIFEST_FILE: &str = "Cargo.toml";

#[cfg(test)]
#[path = "manifest_file_tests.rs"]
mod manifest_file_tests;
