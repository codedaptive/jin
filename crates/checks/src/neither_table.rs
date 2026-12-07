//! `neither_table`: the error for a `--manifest-path` naming a manifest cargo refuses.

use crate::{Check, CoverError};

/// The unresolved error for `check`'s run naming `manifest`, a manifest with neither a `[package]` nor a `[workspace]`
/// table: cargo refuses it, so what the run builds cannot be worked out.
pub(crate) fn neither_table(check: &Check, manifest: &str) -> CoverError {
    CoverError::unresolved(format!(
        "check `{}`: {manifest} has neither [package] nor [workspace], so cargo refuses it: fix the manifest, or name \
         the package with -p or `package`",
        check.id
    ))
}

#[cfg(test)]
#[path = "neither_table_tests.rs"]
mod neither_table_tests;
