//! `reach_unplaced`: the files cargo reads by name, which Tessera cannot place (spec s13 `--reach`).
//!
//! No sibling unit tests: it holds a constant table and no logic; `reach/reach_unplaced_tests.rs` reads it through
//! the registry.

use checks::MANIFEST_FILE;

/// Files cargo reads by name with no import naming them, so a change to one sends a reach run whole:
/// `build.rs` (Cargo Book, "Build Scripts": a build.rs at the package root is compiled and run before the build),
/// `Cargo.toml` (Cargo Book, "The Manifest Format": features, dev-dependencies, targets), `.cargo/config.toml` and
/// `.cargo/config` (Cargo Book, "Configuration": read by cargo from the folder and its parents).
pub(crate) const fn reach_unplaced() -> &'static [&'static str] {
    &["build.rs", MANIFEST_FILE, ".cargo/config.toml", ".cargo/config"]
}
